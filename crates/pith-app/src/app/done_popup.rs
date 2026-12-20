//! Окна «готово»: итог выгрузки в базу и нарезки фрагментов.
//!
//! Обычные окна внутри плеера, а не отдельные окна системы и не модальные:
//! плеер закрывается без их участия, и они закрываются вместе с ним.

use std::path::PathBuf;

use super::PithApp;

/// Сколько окон «готово» держим одновременно: старые вытесняются.
const MAX_POPUPS: usize = 4;

/// Одно окно «готово».
#[derive(Debug, Clone)]
pub struct DonePopup {
    pub id: u64,
    pub title: String,
    pub lines: Vec<String>,
    /// Ссылка (страница базы) — кнопка «Открыть».
    pub link: Option<String>,
    /// Папка с результатом — кнопка «Открыть папку».
    pub folder: Option<PathBuf>,
}

impl PithApp {
    /// Показывает окно «готово».
    pub(super) fn push_done_popup(
        &mut self,
        title: String,
        lines: Vec<String>,
        link: Option<String>,
        folder: Option<PathBuf>,
    ) {
        self.popup_seq += 1;
        self.done_popups.push(DonePopup {
            id: self.popup_seq,
            title,
            lines,
            link,
            folder,
        });

        if self.done_popups.len() > MAX_POPUPS {
            self.done_popups.remove(0);
        }
    }

    pub fn done_popups(&self) -> &[DonePopup] {
        &self.done_popups
    }

    pub fn close_done_popup(&mut self, id: u64) {
        self.done_popups.retain(|popup| popup.id != id);
    }

    /// Окно «готово» об отправке в базу.
    pub(super) fn push_export_popup(&mut self, report: &pith_cev::Report, film: &str) {
        let last = report.first_number + report.created.max(1) - 1;

        let mut lines = vec![
            film.to_string(),
            crate::tr!(
                format!(
                    "Отправлено в базу: {} (номера {}–{last})",
                    report.created, report.first_number
                ),
                format!(
                    "Sent to the database: {} (numbers {}–{last})",
                    report.created, report.first_number
                )
            ),
        ];

        if report.without_actor > 0 {
            lines.push(crate::tr!(
                format!("Без актёра: {}", report.without_actor),
                format!("Without an actor: {}", report.without_actor)
            ));
        }

        self.push_done_popup(
            crate::tr!("Выгрузка в базу готова", "Export to the database done").to_string(),
            lines,
            Some(
                "https://github.com/DjonBeyron/codeeditvideo-projects/blob/main/db/records.json"
                    .to_string(),
            ),
            None,
        );
    }
}
