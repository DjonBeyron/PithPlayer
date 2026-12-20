//! Переименование закладки.
//!
//! Название закладки становится именем вырезанного файла, поэтому
//! поправить его нужно до нарезки, а не переименовывать потом отрезки.

use super::PithApp;

/// Открытый диалог переименования.
#[derive(Debug, Clone)]
pub struct BookmarkRename {
    /// Какую закладку правим — время метки.
    pub time_ms: i64,
    pub name: String,
    /// Русский перевод реплики (поле `rus` в базе).
    pub rus: String,
    /// Название и перевод, с которых начали, — по ним видно, что менялось.
    pub was_name: String,
    pub was_rus: String,
    /// Кто в кадре: по полю на актёра. В списке отрезков не показываются —
    /// видны только здесь. Всегда есть хотя бы одно поле.
    pub actors: Vec<String>,
    /// Только что добавили поле кнопкой «+» — ему нужен фокус.
    pub focus_new_actor: bool,
    /// Полю ещё нужно отдать фокус.
    pub focus_pending: bool,
    /// Какому полю отдать фокус: пустое название — ему, заполненное —
    /// актёру (курсор в конце).
    pub focus_actor: bool,
}

impl PithApp {
    pub fn bookmark_rename(&self) -> Option<&BookmarkRename> {
        self.bookmark_rename.as_ref()
    }

    pub fn bookmark_rename_mut(&mut self) -> Option<&mut BookmarkRename> {
        self.bookmark_rename.as_mut()
    }

    /// Открывает переименование закладки активного списка.
    pub fn open_bookmark_rename(&mut self, time_ms: i64) {
        let current = self
            .current_bookmarks()
            .and_then(|v| v.active())
            .and_then(|list| list.bookmarks.iter().find(|b| b.time_ms == time_ms))
            .cloned();

        let mut name = current
            .as_ref()
            .and_then(|b| b.name.clone())
            .unwrap_or_default();

        // Пустое название: если включена автовставка, кладём текст из буфера.
        if name.trim().is_empty() && self.settings.rename_autopaste {
            name = clipboard_line().unwrap_or_default();
        }

        let focus_actor = !name.trim().is_empty();
        let rus = current
            .as_ref()
            .and_then(|b| b.rus.clone())
            .unwrap_or_default();
        let was_name = current
            .as_ref()
            .and_then(|b| b.name.clone())
            .unwrap_or_default();

        self.bookmark_rename = Some(BookmarkRename {
            time_ms,
            name,
            was_rus: rus.clone(),
            rus,
            was_name,
            actors: actor_fields(current.as_ref().and_then(|b| b.actor.as_deref())),
            focus_new_actor: false,
            focus_pending: true,
            focus_actor,
        });
    }

    /// Включает и выключает автовставку из буфера. Запоминается.
    pub fn set_rename_autopaste(&mut self, on: bool) {
        self.settings.rename_autopaste = on;
        self.save_settings();

        // Включили при пустом названии — вставляем сразу.
        if on
            && let Some(fields) = self.bookmark_rename.as_mut()
            && fields.name.trim().is_empty()
            && let Some(line) = clipboard_line()
        {
            fields.name = line;
            fields.focus_pending = true;
            fields.focus_actor = true;
        }
    }

    /// Где стоит окно переименования.
    pub fn place_rename_window(
        &mut self,
        builder: egui::ViewportBuilder,
        default_size: [f32; 2],
    ) -> egui::ViewportBuilder {
        let saved = self.settings.rename_window;

        super::child_window::place(builder, saved, default_size, &mut self.rename_placed)
    }

    /// Запоминает, куда окно перетащили (на диск — при закрытии).
    pub fn track_rename_window(&mut self, ctx: &egui::Context) {
        if let Some(geometry) = super::child_window::geometry(ctx) {
            self.settings.rename_window = Some(geometry);
        }
    }

    /// Кнопка «+»: ещё одно поле для актёра.
    pub fn add_rename_actor(&mut self) {
        if let Some(fields) = self.bookmark_rename.as_mut() {
            fields.actors.push(String::new());
            fields.focus_new_actor = true;
        }
    }

    pub fn close_bookmark_rename(&mut self) {
        self.bookmark_rename = None;
        // Спрятанное окно система уничтожает: следующее ставим на место заново.
        self.rename_placed = false;
        self.save_settings();
    }

    /// Применяет новое название и актёра.
    ///
    /// Пустое имя убирает название вовсе — тогда подписью снова служит
    /// время, как у закладки, поставленной без субтитров. Пустой актёр
    /// точно так же стирает прежнего.
    pub fn apply_bookmark_rename(&mut self) {
        let Some(dialog) = self.bookmark_rename.take() else {
            return;
        };

        let name = dialog.name.trim().to_string();
        // Несколько актёров уходят одной строкой через « || ».
        let actor = pith_store::join_actors(&dialog.actors);
        let Some(video) = self.current_bookmarks_mut() else {
            return;
        };

        let Some(list) = video.active_mut() else {
            return;
        };

        let Some(bookmark) = list
            .bookmarks
            .iter_mut()
            .find(|b| b.time_ms == dialog.time_ms)
        else {
            return;
        };

        bookmark.name = if name.is_empty() {
            None
        } else {
            Some(name.clone())
        };

        // Перевод: правили руками — берём правку; поменяли реплику, а перевод
        // не трогали — старый перевод не годится, подхватим новый.
        let rus = dialog.rus.trim().to_string();
        let name_changed = name != dialog.was_name.trim();
        let stale = name_changed && rus == dialog.was_rus.trim();
        bookmark.rus = (!rus.is_empty() && !stale).then_some(rus);
        let retranslate = stale.then(|| name.clone());
        bookmark.actor = if actor.is_empty() { None } else { Some(actor) };

        let key = (self.video_key_for_rename(), dialog.time_ms);
        self.bookmarks.save();

        if let (Some(text), (Some((video, list)), time_ms)) = (retranslate, key) {
            self.queue_translation(video, list, time_ms, &text);
        }

        self.rename_placed = false;
        self.save_settings();
        self.show_notice(crate::tr!("Закладка переименована", "Bookmark renamed"));
    }
}

impl PithApp {
    /// Видео и активный список — куда относится правка названия.
    fn video_key_for_rename(&self) -> Option<(String, String)> {
        Some((
            self.current_video_name()?,
            self.current_bookmarks()?.active_list.clone(),
        ))
    }
}

/// Поля актёров для диалога: по одному на актёра, а пустому — одно пустое.
fn actor_fields(actor: Option<&str>) -> Vec<String> {
    let mut fields = pith_store::split_actors(actor.unwrap_or_default());

    if fields.is_empty() {
        fields.push(String::new());
    }

    fields
}

/// Текст из буфера обмена одной строкой: переводы строк — пробелами,
/// ведущие тире (как у реплик из субтитров) убираются.
fn clipboard_line() -> Option<String> {
    let text = arboard::Clipboard::new().ok()?.get_text().ok()?;
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = crate::text::strip_leading_dashes(&joined)
        .trim()
        .to_string();

    (!cleaned.is_empty()).then_some(cleaned)
}
