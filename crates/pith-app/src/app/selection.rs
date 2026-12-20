//! Выделение закладок в списке: актёра можно записать сразу пачкой.

use std::collections::HashSet;

use super::PithApp;

/// Выделенные закладки одного списка одного видео.
#[derive(Default)]
pub struct BookmarkSelection {
    video: String,
    list: String,
    times: HashSet<i64>,
}

impl PithApp {
    /// Видео и активный список, которым принадлежит выделение сейчас.
    fn selection_scope(&self) -> Option<(String, String)> {
        Some((
            self.current_video_name()?,
            self.current_bookmarks()?.active_list.clone(),
        ))
    }

    /// Выделение относится к открытому видео и активному списку.
    fn selection_is_current(&self) -> bool {
        self.selection_scope().is_some_and(|(video, list)| {
            video == self.selection.video && list == self.selection.list
        })
    }

    /// Сколько закладок выделено.
    pub fn selection_count(&self) -> usize {
        if self.selection_is_current() {
            self.selection.times.len()
        } else {
            0
        }
    }

    pub fn is_selected(&self, time_ms: i64) -> bool {
        self.selection_is_current() && self.selection.times.contains(&time_ms)
    }

    /// Выделенные закладки по времени.
    pub fn selected_times(&self) -> Vec<i64> {
        if !self.selection_is_current() {
            return Vec::new();
        }

        let mut times: Vec<i64> = self.selection.times.iter().copied().collect();
        times.sort_unstable();
        times
    }

    /// Ставит или снимает отметку у одной закладки.
    pub fn toggle_selected(&mut self, time_ms: i64) {
        self.adopt_selection_scope();

        if !self.selection.times.remove(&time_ms) {
            self.selection.times.insert(time_ms);
        }
    }

    /// Выделяет все закладки активного списка, а если все уже выделены, снимает.
    pub fn toggle_select_all(&mut self) {
        self.adopt_selection_scope();

        let all: Vec<i64> = self
            .current_bookmarks()
            .and_then(|v| v.active())
            .map(|list| list.bookmarks.iter().map(|b| b.time_ms).collect())
            .unwrap_or_default();

        if all.iter().all(|t| self.selection.times.contains(t)) {
            self.selection.times.clear();
        } else {
            self.selection.times = all.into_iter().collect();
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.times.clear();
    }

    /// Выделение переходит на открытое видео и активный список; чужое сбрасывается.
    fn adopt_selection_scope(&mut self) {
        if self.selection_is_current() {
            return;
        }

        if let Some((video, list)) = self.selection_scope() {
            self.selection = BookmarkSelection {
                video,
                list,
                times: HashSet::new(),
            };
        }
    }
}
