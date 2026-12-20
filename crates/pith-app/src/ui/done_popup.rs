//! Окна «готово» поверх кадра: не блокируют ничего и закрываются вместе с плеером.

use crate::app::PithApp;
use crate::theme;
use crate::tr;

/// Ширина окна.
const WIDTH: f32 = 340.0;

/// Отступ от края окна плеера и между окнами.
const MARGIN: f32 = 16.0;

pub fn show(app: &mut PithApp, ctx: &egui::Context) {
    let popups = app.done_popups().to_vec();
    let mut closed = Vec::new();
    let mut offset = MARGIN;

    for popup in popups.iter().rev() {
        let response = egui::Window::new(
            egui::RichText::new(&popup.title)
                .color(theme::SUCCESS)
                .strong(),
        )
        .id(egui::Id::new(("done_popup", popup.id)))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-MARGIN, -offset))
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .default_width(WIDTH)
        .show(ctx, |ui| {
            ui.set_width(WIDTH);

            for line in &popup.lines {
                ui.add(
                    egui::Label::new(egui::RichText::new(line).color(theme::TEXT_PRIMARY)).wrap(),
                );
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if let Some(link) = &popup.link
                    && ui
                        .link(tr!("Открыть базу на GitHub", "Open the database on GitHub"))
                        .clicked()
                {
                    ctx.open_url(egui::OpenUrl::new_tab(link));
                }

                if let Some(folder) = &popup.folder
                    && ui.button(tr!("Открыть папку", "Open the folder")).clicked()
                {
                    let _ = std::process::Command::new("explorer").arg(folder).spawn();
                }

                if ui.button(tr!("Закрыть", "Close")).clicked() {
                    closed.push(popup.id);
                }
            });
        });

        // Следующее окно — выше этого.
        if let Some(inner) = response {
            offset += inner.response.rect.height() + 8.0;
        }
    }

    for id in closed {
        app.close_done_popup(id);
    }
}
