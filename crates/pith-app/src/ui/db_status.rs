//! Строка внизу панели отрезков: подключена ли база к плееру.

use crate::app::{DbStatus, PithApp};
use crate::theme;
use crate::tr;

/// Высота строки статуса.
pub(super) const HEIGHT: f32 = 24.0;

pub(super) fn show(app: &mut PithApp, ui: &mut egui::Ui) {
    let (color, text, hint) = if !app.db_has_token() {
        (
            theme::ERROR,
            tr!(
                "База не подключена: нужен токен GitHub",
                "Database not connected: a GitHub token is needed"
            )
            .to_string(),
            tr!(
                "Нажмите, чтобы открыть «Интеграции»",
                "Click to open Integrations"
            ),
        )
    } else {
        match app.db_status() {
            DbStatus::Connected(records) => (
                theme::SUCCESS,
                tr!(
                    format!("База подключена · записей {records}"),
                    format!("Database connected · {records} records")
                ),
                tr!("Нажмите, чтобы проверить ещё раз", "Click to check again"),
            ),
            DbStatus::Failed(why) => (
                egui::Color32::from_rgb(230, 170, 60),
                tr!(
                    format!("База недоступна: {why}"),
                    format!("Database unavailable: {why}")
                ),
                tr!("Нажмите, чтобы проверить ещё раз", "Click to check again"),
            ),
            DbStatus::Unknown | DbStatus::Checking => (
                theme::PANEL_MUTED,
                tr!(
                    "Проверяю подключение к базе…",
                    "Checking the database connection…"
                )
                .to_string(),
                tr!("Подождите", "Please wait"),
            ),
        }
    };

    let response = ui
        .horizontal(|ui| {
            let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, color);

            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .color(theme::TEXT_SECONDARY)
                        .size(12.0),
                )
                .truncate()
                .sense(egui::Sense::click()),
            )
        })
        .inner
        .on_hover_text(hint)
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    if response.clicked() {
        if app.db_has_token() {
            app.recheck_db();
        } else {
            app.open_integrations();
        }
    }
}
