//! Перевод на русский при выгрузке: сначала DeepL, а если не вышло — выбор.
//!
//! Порядок такой. Записи без перевода (поле `rus`) переводятся через DeepL.
//! Не получилось — например, нет ключа или кончился лимит — рабочий поток
//! останавливается и спрашивает человека в окне выгрузки: повторить,
//! пропустить или отменить. «Пропустить» берёт перевод из русских субтитров
//! по тому же времени, что у закладки.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use pith_cev::Entry;
use pith_mpv::{Track, TrackKind};
use pith_subs::Cue;

use super::PithApp;
use super::export::ExportStage;
use super::export_event::ExportEvent;
use super::export_log::{LogKind, LogLine};

/// Что решил человек, когда перевод не получился.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Попробовать DeepL ещё раз (например, после ввода ключа).
    Retry,
    /// Пропустить DeepL: взять перевод из субтитров.
    Subtitles,
    /// Отменить выгрузку.
    Cancel,
}

/// Откуда брать русские субтитры.
#[derive(Debug, Clone)]
pub enum SubSource {
    /// Дорожка внутри видео: её номер среди дорожек субтитров.
    Embedded(i64),
    /// Отдельный файл рядом с видео.
    External(PathBuf),
}

/// Всё, что нужно рабочему потоку для перевода.
pub(super) struct TranslateCtx {
    pub key: String,
    pub video: PathBuf,
    pub subs: Option<SubSource>,
    pub decisions: Receiver<Decision>,
}

/// На сколько секунд от реплики ещё считается «тем же временем».
const NEAR_SEC: f64 = 1.5;

impl PithApp {
    /// Русская дорожка субтитров: язык `rus`/`ru` или «рус» в названии,
    /// а если такой нет — вторые субтитры (их и включают как перевод).
    pub(super) fn russian_subtitle_source(&self) -> Option<SubSource> {
        let subtitles: Vec<&Track> = self
            .tracks
            .iter()
            .filter(|t| t.kind == TrackKind::Subtitle)
            .collect();

        let secondary = self
            .selected_tracks()
            .secondary_subtitle
            .and_then(|id| subtitles.iter().copied().find(|t| t.id == id));

        let chosen = secondary
            .filter(|t| is_russian(t))
            .or_else(|| subtitles.iter().copied().find(|t| is_russian(t)))
            .or(secondary)?;

        if let Some(file) = &chosen.external_file {
            return Some(SubSource::External(PathBuf::from(file)));
        }

        subtitles
            .iter()
            .position(|t| t.id == chosen.id)
            .map(|index| SubSource::Embedded(index as i64))
    }

    /// Решение человека в окне выгрузки.
    pub fn export_decide(&mut self, decision: Decision) {
        let Some(dialog) = self.export.as_mut() else {
            return;
        };

        let total = match dialog.stage {
            ExportStage::TranslationProblem { total, .. } => total,
            _ => return,
        };

        if let Some(sender) = dialog.decision.as_ref() {
            let _ = sender.send(decision);
        }

        dialog.stage = ExportStage::Working { done: 0, total };
    }
}

fn is_russian(track: &Track) -> bool {
    let text = track.search_text();
    let lang = track.lang.as_deref().unwrap_or_default().to_lowercase();

    lang == "ru" || lang == "rus" || text.contains("рус") || text.contains("russian")
}

/// Доводит до конца перевод записей. `false` — выгрузку отменили.
///
/// Работает в потоке выгрузки; на неудаче ждёт ответа человека.
pub(super) fn resolve(
    entries: &mut [Entry],
    times: &[i64],
    ctx: &TranslateCtx,
    sender: &Sender<ExportEvent>,
) -> bool {
    loop {
        let missing = missing(entries);
        if missing.is_empty() {
            return true;
        }

        log(
            sender,
            LogKind::Step,
            crate::tr!(
                format!("Перевожу на русский через DeepL: {}", missing.len()),
                format!("Translating to Russian with DeepL: {}", missing.len())
            ),
        );

        let reason = match try_deepl(entries, &missing, &ctx.key) {
            Ok(()) => return true,
            Err(reason) => reason,
        };

        let left = self::missing(entries).len();
        log(
            sender,
            LogKind::Failed,
            crate::tr!(
                format!("Перевод не получился: {reason}"),
                format!("Translation failed: {reason}")
            ),
        );

        let _ = sender.send(ExportEvent::TranslationProblem {
            reason,
            missing: left,
            has_subs: ctx.subs.is_some(),
        });

        match ctx.decisions.recv() {
            Ok(Decision::Retry) => continue,
            Ok(Decision::Subtitles) => {
                fill_from_subtitles(entries, times, ctx, sender);
                return true;
            }
            Ok(Decision::Cancel) | Err(_) => return false,
        }
    }
}

/// Записи, которым ещё нужен перевод: реплика есть, русской в ней нет.
fn missing(entries: &[Entry]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.rus.trim().is_empty()
                && !e.text.trim().is_empty()
                && !super::deepl_rus::has_cyrillic(&e.text)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Переводит через DeepL. Первая неудача останавливает перевод и возвращается
/// причиной; уже переведённое остаётся в записях.
fn try_deepl(entries: &mut [Entry], missing: &[usize], key: &str) -> Result<(), String> {
    let Some(client) = pith_deepl::Deepl::new(key) else {
        return Err(crate::tr!(
            "не задан ключ DeepL (меню → «Интеграции»)",
            "the DeepL key is not set (menu → Integrations)"
        )
        .to_string());
    };

    for &index in missing {
        let rus = client
            .translate(entries[index].text.trim(), "RU")
            .map_err(|e| e.to_string())?;
        entries[index].rus = rus;
    }

    Ok(())
}

/// Берёт перевод из русских субтитров по времени закладки.
fn fill_from_subtitles(
    entries: &mut [Entry],
    times: &[i64],
    ctx: &TranslateCtx,
    sender: &Sender<ExportEvent>,
) {
    let cues = ctx
        .subs
        .as_ref()
        .and_then(|source| load_cues(&ctx.video, source));

    let Some(cues) = cues else {
        log(
            sender,
            LogKind::Failed,
            crate::tr!(
                "Русских субтитров не нашлось — записи уйдут без перевода",
                "No Russian subtitles found — records go without a translation"
            )
            .to_string(),
        );
        return;
    };

    let mut filled = 0;

    for index in missing(entries) {
        let Some(time_ms) = times.get(index) else {
            continue;
        };

        if let Some(cue) = cue_near(&cues, *time_ms as f64 / 1000.0) {
            let text = crate::text::strip_leading_dashes(&cue.single_line());
            let text = text.trim();

            if !text.is_empty() {
                entries[index].rus = text.to_string();
                filled += 1;
            }
        }
    }

    log(
        sender,
        LogKind::Step,
        crate::tr!(
            format!("Перевод из субтитров: {filled}"),
            format!("Translation from subtitles: {filled}")
        ),
    );
}

fn load_cues(video: &Path, source: &SubSource) -> Option<Vec<Cue>> {
    let result = match source {
        SubSource::Embedded(index) => pith_subs::extract_track(video, *index),
        SubSource::External(path) => pith_subs::read_external(path),
    };

    result
        .inspect_err(|e| tracing::warn!(error = %e, "русские субтитры не прочитались"))
        .ok()
        .filter(|cues| !cues.is_empty())
}

/// Реплика, звучащая в этот момент, а если тишина — ближайшая не дальше `NEAR_SEC`.
fn cue_near(cues: &[Cue], time: f64) -> Option<&Cue> {
    let distance = |cue: &Cue| {
        if time < cue.start {
            cue.start - time
        } else if time > cue.end {
            time - cue.end
        } else {
            0.0
        }
    };

    cues.iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .filter(|cue| distance(cue) <= NEAR_SEC)
}

fn log(sender: &Sender<ExportEvent>, kind: LogKind, text: String) {
    let _ = sender.send(ExportEvent::Log(LogLine::new(kind, text)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: f64, end: f64, text: &str) -> Cue {
        Cue {
            start,
            end,
            text: text.to_string(),
        }
    }

    #[test]
    fn перевод_берётся_с_того_же_времени() {
        let cues = vec![cue(1.0, 3.0, "Привет"), cue(10.0, 12.0, "Пока")];

        assert_eq!(
            cue_near(&cues, 2.0).map(|c| c.text.as_str()),
            Some("Привет")
        );
        // Тишина сразу после реплики — ещё «то же время».
        assert_eq!(
            cue_near(&cues, 3.8).map(|c| c.text.as_str()),
            Some("Привет")
        );
        // Далеко от любой реплики — перевода нет.
        assert!(cue_near(&cues, 6.0).is_none());
    }
}
