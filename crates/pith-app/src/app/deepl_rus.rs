//! Русский перевод закладок: подхватывается сам при добавлении закладки
//! и уходит в базу в поле `rus`.
//!
//! Нужен ключ DeepL. Нет ключа, реплика уже по-русски или перевод не вышел —
//! закладка остаётся без перевода, и это не ошибка: при выгрузке плеер
//! попробует ещё раз.

use std::sync::mpsc::{Receiver, channel};

use pith_deepl::Deepl;

use super::PithApp;

/// Язык, на который переводятся реплики для базы.
const TARGET: &str = "RU";

/// Перевод одной закладки, идущий в фоне.
pub struct RusJob {
    video: String,
    list: String,
    time_ms: i64,
    text: String,
    receiver: Receiver<Result<String, String>>,
}

/// Есть ли в строке кириллица: переводить русское на русский незачем.
pub(super) fn has_cyrillic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

impl PithApp {
    /// Ставит перевод в очередь для закладки текущего видео и активного списка.
    pub(super) fn queue_translation_here(&mut self, time_ms: i64, text: &str) {
        let (Some(video), Some(list)) = (
            self.current_video_name(),
            self.current_bookmarks().map(|v| v.active_list.clone()),
        ) else {
            return;
        };

        self.queue_translation(video, list, time_ms, text);
    }

    /// Ставит перевод в очередь для заданной закладки.
    pub(super) fn queue_translation(
        &mut self,
        video: String,
        list: String,
        time_ms: i64,
        text: &str,
    ) {
        let text = text.trim();

        if text.is_empty() || has_cyrillic(text) || self.deepl.settings.token.trim().is_empty() {
            return;
        }

        self.deepl
            .rus_queue
            .push((video, list, time_ms, text.to_string()));
    }

    /// Запускает переводы из очереди и забирает готовые. Каждый кадр.
    pub(super) fn poll_rus(&mut self, ctx: &egui::Context) {
        for (video, list, time_ms, text) in std::mem::take(&mut self.deepl.rus_queue) {
            self.start_rus_job(ctx, video, list, time_ms, text);
        }

        let mut finished = Vec::new();
        let mut index = 0;

        while index < self.deepl.rus_jobs.len() {
            match self.deepl.rus_jobs[index].receiver.try_recv() {
                Ok(answer) => finished.push((self.deepl.rus_jobs.remove(index), answer)),
                Err(_) => index += 1,
            }
        }

        for (job, answer) in finished {
            self.apply_rus(&job, answer);
        }
    }

    fn start_rus_job(
        &mut self,
        ctx: &egui::Context,
        video: String,
        list: String,
        time_ms: i64,
        text: String,
    ) {
        let (sender, receiver) = channel();

        // Уже переводили эту реплику — берём из памяти, сеть не нужна.
        if let Some(known) = self.deepl.cache.get(&(text.clone(), TARGET.to_string())) {
            let _ = sender.send(Ok(known.clone()));
        } else if let Some(client) = Deepl::new(&self.deepl.settings.token) {
            let (query, ctx) = (text.clone(), ctx.clone());

            std::thread::spawn(move || {
                let _ = sender.send(client.translate(&query, TARGET).map_err(|e| e.to_string()));
                ctx.request_repaint();
            });
        } else {
            return;
        }

        self.deepl.rus_jobs.push(RusJob {
            video,
            list,
            time_ms,
            text,
            receiver,
        });
    }

    /// Кладёт перевод в закладку, если у неё ещё нет своего.
    fn apply_rus(&mut self, job: &RusJob, answer: Result<String, String>) {
        let rus = match answer {
            Ok(rus) if !rus.trim().is_empty() => rus.trim().to_string(),
            Ok(_) => return,
            Err(why) => {
                tracing::warn!(причина = %why, "русский перевод закладки не получен");
                return;
            }
        };

        self.deepl
            .cache
            .insert((job.text.clone(), TARGET.to_string()), rus.clone());

        let duration = self.settings.fragments.duration_sec;
        let buffer = self.settings.fragments.buffer_sec;
        let video = self.bookmarks.for_video_mut(&job.video, duration, buffer);

        let Some(list) = video.find_mut(&job.list) else {
            return;
        };
        let Some(bookmark) = list.bookmarks.iter().find(|b| b.time_ms == job.time_ms) else {
            return;
        };

        // Реплику сменили или перевод уже вписан руками — не трогаем.
        if bookmark.rus.is_some()
            || bookmark.name.as_deref().map(str::trim) != Some(job.text.as_str())
        {
            return;
        }

        list.set_rus(job.time_ms, Some(rus));
        self.bookmarks.save();
        tracing::debug!(время = job.time_ms, "русский перевод закладки подхвачен");
    }
}

#[cfg(test)]
mod tests {
    use super::has_cyrillic;

    #[test]
    fn кириллица_узнаётся() {
        assert!(has_cyrillic("Привет, world"));
        assert!(!has_cyrillic("Hello, world"));
    }
}
