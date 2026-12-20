//! Закладки: добавление, удаление, отрезки для полосы перемотки.

use std::path::Path;

use pith_store::{BookmarkList, VideoBookmarks};

use super::PithApp;
use crate::theme;
use crate::ui::FragmentRange;

/// Насколько приглушаются отрезки неактивных списков.
const DIMMED: f32 = 0.4;

impl PithApp {
    /// Ключ текущего видео в хранилище закладок — имя файла без расширения.
    fn video_key(&self) -> Option<String> {
        self.current_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
    }

    /// Название текущего видео — имя файла без расширения.
    pub fn current_video_name(&self) -> Option<String> {
        self.video_key()
    }

    /// Открыт ли файл.
    ///
    /// Отдельная проверка от `current_bookmarks`: у только что открытого
    /// видео записи в хранилище ещё нет, но панель отрезков работать обязана.
    pub fn has_open_file(&self) -> bool {
        self.current_path.is_some()
    }

    /// Закладки текущего видео.
    pub fn current_bookmarks(&self) -> Option<&VideoBookmarks> {
        let key = self.video_key()?;
        self.bookmarks.for_video(&key)
    }

    /// Закладки текущего видео для правки; запись создаётся при первом обращении.
    pub(super) fn current_bookmarks_mut(&mut self) -> Option<&mut VideoBookmarks> {
        let key = self.video_key()?;
        let duration = self.settings.fragments.duration_sec;
        let buffer = self.settings.fragments.buffer_sec;

        Some(self.bookmarks.for_video_mut(&key, duration, buffer))
    }

    /// Ставит закладку на текущей позиции.
    ///
    /// Название по умолчанию — реплика субтитров: в v4 закладки чаще всего
    /// подписывались именно фразой из фильма.
    pub fn add_bookmark_here(&mut self) {
        let Some(engine) = self.engine.as_ref() else {
            return;
        };

        let time_ms = (engine.state().position * 1000.0) as i64;
        let name = self
            .subtitle_text
            .main
            .clone()
            .or_else(|| self.recent_subtitle_line())
            .and_then(clean_name);

        let unnamed = name.is_none();

        // Нет ни реплики, ни недавней — берём текст с кадра, если это включено.
        if self.add_bookmark(time_ms, name) && unnamed {
            self.ocr.queue.push(time_ms);
        }
    }

    /// Ставит закладку на указанной секунде.
    ///
    /// Нужна поиску по субтитрам: закладка ставится прямо из списка
    /// найденного, не перематывая туда и не дожидаясь реплики.
    pub fn add_bookmark_at(&mut self, seconds: f64, name: Option<String>) {
        let time_ms = (seconds.max(0.0) * 1000.0) as i64;
        let _ = self.add_bookmark(time_ms, name.and_then(clean_name));
    }

    /// Общая часть: кладёт метку в активный список и сохраняет закладки.
    fn add_bookmark(&mut self, time_ms: i64, name: Option<String>) -> bool {
        let Some(key) = self.video_key() else {
            self.show_notice(crate::tr!("Файл не открыт", "No file open"));
            return false;
        };

        let duration = self.settings.fragments.duration_sec;
        let buffer = self.settings.fragments.buffer_sec;

        let video = self.bookmarks.for_video_mut(&key, duration, buffer);
        let Some(list) = video.active_mut() else {
            return false;
        };

        if list.add(time_ms, name.clone()) {
            crate::slow::probe("сохранение закладок", || {
                self.bookmarks.save()
            });
            // Слова реплики спросим прямо сейчас, в фоне: к выгрузке они
            // уже будут в памяти, и ждать словари не придётся.
            if let Some(line) = name.as_deref() {
                self.warm_words(line);
                // Русский перевод подхватывается сам, в фоне.
                self.queue_translation_here(time_ms, line);
            }

            let label = name.unwrap_or_else(|| crate::tr!("закладка", "bookmark").into());
            self.show_notice(&crate::tr!(
                format!("Добавлено: {label}"),
                format!("Added: {label}")
            ));
            tracing::info!(time_ms, "закладка добавлена");
            true
        } else {
            self.show_notice(crate::tr!(
                "Здесь уже есть закладка",
                "There is already a bookmark here"
            ));
            false
        }
    }

    /// Переход к закладке из списка: на заданное число секунд раньше метки.
    ///
    /// Смещение только для просмотра — чтобы увидеть, что было перед репликой;
    /// сама метка и нарезка не двигаются.
    pub fn jump_to_bookmark(&mut self, seconds: f64) {
        let offset = f64::from(self.settings.fragments.preview_offset_sec);

        self.seek_absolute((seconds - offset).max(0.0));
    }

    /// Убирает закладку, ближайшую к текущей позиции.
    pub fn remove_bookmark_here(&mut self) {
        let Some(key) = self.video_key() else {
            return;
        };

        let Some(engine) = self.engine.as_ref() else {
            return;
        };

        let time_ms = (engine.state().position * 1000.0) as i64;
        let duration = self.settings.fragments.duration_sec;
        let buffer = self.settings.fragments.buffer_sec;

        let video = self.bookmarks.for_video_mut(&key, duration, buffer);
        let Some(list) = video.active_mut() else {
            return;
        };

        // Ближайшая метка в пределах длительности фрагмента.
        let nearest = list
            .bookmarks
            .iter()
            .min_by_key(|b| (b.time_ms - time_ms).abs())
            .filter(|b| (b.time_ms - time_ms).abs() < i64::from(duration) * 1000)
            .map(|b| b.time_ms);

        match nearest {
            Some(found) if list.remove_at(found) => {
                self.bookmarks.save();
                self.show_notice(crate::tr!("Закладка убрана", "Bookmark removed"));
            }
            _ => self.show_notice(crate::tr!("Рядом нет закладок", "No bookmarks nearby")),
        }
    }

    /// Отрезки всех списков — те самые цветные области на полосе.
    ///
    /// Каждому списку — свой цвет, чтобы было видно принадлежность метки
    /// (PLAN.md §6.5). Неактивные приглушены, активный рисуется последним
    /// и потому остаётся поверх остальных. Закладка с актёром выбивается
    /// из цвета списка зелёным: подписанные метки видно с одного взгляда.
    pub fn fragment_ranges(&self) -> Vec<FragmentRange> {
        let Some(video) = self.current_bookmarks() else {
            return Vec::new();
        };

        let mut ranges = Vec::new();

        for (index, list) in video.lists.iter().enumerate() {
            let active = list.name == video.active_list;
            if active {
                continue;
            }
            push_ranges(&mut ranges, list, theme::list_color(index), DIMMED);
        }

        if let Some((index, list)) = video
            .lists
            .iter()
            .enumerate()
            .find(|(_, l)| l.name == video.active_list)
        {
            push_ranges(&mut ranges, list, theme::list_color(index), 1.0);
        }

        ranges
    }

    /// Цвет активного списка — им же помечены строки в панели.
    pub fn active_list_color(&self) -> egui::Color32 {
        let index = self
            .current_bookmarks()
            .and_then(|v| v.lists.iter().position(|l| l.name == v.active_list))
            .unwrap_or(0);

        theme::list_color(index)
    }

    /// Куда складывать отрезки активного списка.
    pub fn fragments_output_dir(&self) -> Option<std::path::PathBuf> {
        let list_dir = self
            .current_bookmarks()
            .and_then(|v| v.active())
            .and_then(|l| l.output_dir.clone());

        self.output_dir_or_default(list_dir)
    }

    /// Куда складывать отрезки указанного списка.
    ///
    /// У списка может быть своя папка; иначе берётся общая из настроек,
    /// а если и её нет — папка рядом с исходным файлом.
    pub(super) fn output_dir_for(&self, list: &BookmarkList) -> Option<std::path::PathBuf> {
        self.output_dir_or_default(list.output_dir.clone())
    }

    fn output_dir_or_default(
        &self,
        list_dir: Option<std::path::PathBuf>,
    ) -> Option<std::path::PathBuf> {
        list_dir
            .or_else(|| self.settings.fragments.output_dir.clone())
            .or_else(|| {
                self.current_path
                    .as_ref()
                    .and_then(|p| p.parent())
                    .map(Path::to_path_buf)
            })
    }
}

/// Готовит реплику к роли названия закладки.
fn clean_name(line: String) -> Option<String> {
    crate::text::to_single_line(&line)
}

/// Складывает отрезки списка в общий набор для полосы перемотки.
///
/// `dim` приглушает цвет неактивных списков. Закладке с актёром цвет списка
/// не достаётся: она рисуется зелёным, но приглушается наравне с соседями —
/// иначе метка чужого списка лезла бы вперёд активного.
fn push_ranges(
    ranges: &mut Vec<FragmentRange>,
    list: &BookmarkList,
    color: egui::Color32,
    dim: f32,
) {
    ranges.extend(list.bookmarks.iter().map(|b| {
        let color = if b.actor.is_some() {
            theme::ACTOR_MARK
        } else {
            color
        };

        FragmentRange::from_bookmark(
            b.seconds(),
            f64::from(list.buffer_sec),
            f64::from(list.duration_sec),
            color.gamma_multiply(dim),
        )
    }));
}
