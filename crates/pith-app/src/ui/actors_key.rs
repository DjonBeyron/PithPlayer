//! Верх окна актёров: режим «+» и просьба ключа базы фильмов.

use crate::app::PithApp;
use crate::theme;
use crate::tr;

/// Где взять ключ доступа к базе.
const KEY_URL: &str = "https://www.themoviedb.org/settings/api";

/// Переключатель «+»: следующий выбранный актёр добавляется к закладке.
pub(super) fn show_add_mode(app: &mut PithApp, ui: &mut egui::Ui) {
    let mut on = app.actors_state().add_mode;

    if ui
        .checkbox(
            &mut on,
            tr!("+ добавлять к записанным", "+ add to those already set"),
        )
        .on_hover_text(tr!(
            "Несколько актёров у одной закладки уйдут в базу как «актёр1 || актёр2». \
             Зажатый Shift делает то же для одного щелчка.",
            "Several actors on one bookmark go to the database as «actor1 || actor2». \
             Holding Shift does the same for one click."
        ))
        .changed()
    {
        app.set_actors_add_mode(on);
    }

    let selected = app.selection_count();
    if selected > 0 {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(tr!(
                    format!("Выбрано закладок: {selected} — актёр запишется всем"),
                    format!("Bookmarks selected: {selected} — the actor goes to all of them")
                ))
                .color(theme::PANEL_ACCENT)
                .size(12.0),
            );
            if ui.small_button(tr!("Снять", "Clear")).clicked() {
                app.clear_selection();
            }
        });
    }

    ui.add_space(6.0);
}

/// Просьба ключа — вместо всего остального, пока его нет.
pub(super) fn show_key_request(app: &mut PithApp, ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new(tr!(
            "Нужен ключ доступа к базе фильмов",
            "A movie database key is needed"
        ))
        .color(theme::TEXT_PRIMARY)
        .size(15.0)
        .strong(),
    );

    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(tr!(
                "Ключ бесплатный и выдаётся сразу после регистрации. \
                 Нужен короткий «API Key (v3 auth)», а не длинный токен.",
                "The key is free and issued right after signing up. \
                 You need the short «API Key (v3 auth)», not the long token."
            ))
            .color(theme::PANEL_MUTED)
            .size(12.0),
        )
        .wrap(),
    );

    ui.add_space(6.0);
    ui.hyperlink_to(egui::RichText::new(KEY_URL).size(12.0), KEY_URL);

    ui.add_space(10.0);

    let response = ui.add(
        egui::TextEdit::singleline(app.actors_key_input())
            .hint_text(tr!("Вставьте ключ сюда", "Paste the key here"))
            .desired_width(f32::INFINITY),
    );

    let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

    ui.add_space(8.0);

    if ui.button(tr!("Сохранить ключ", "Save the key")).clicked() || entered {
        app.save_tmdb_key();
    }

    ui.add_space(14.0);
    if ui
        .button(tr!(
            "Без ключа — вписывать вручную",
            "No key — enter the cast by hand"
        ))
        .clicked()
    {
        app.set_manual_mode(true);
    }
}
