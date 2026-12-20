//! Предупреждение при попытке закрыть плеер, пока идёт работа.

use crate::app::PithApp;
use crate::theme;
use crate::tr;

pub fn show(app: &mut PithApp, ctx: &egui::Context) {
    let Some(work) = app.close_warning() else {
        return;
    };

    let mut stay = false;
    let mut leave = false;

    egui::Modal::new(egui::Id::new("close_guard")).show(ctx, |ui| {
        ui.set_width(400.0);

        ui.heading(egui::RichText::new(tr!("Плеер пока нельзя закрыть", "The player cannot be closed yet")).color(theme::ERROR));
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(tr!(
                format!("Сейчас идёт: {work}. Если закрыть плеер, работа оборвётся, и часть данных потеряется. Дождитесь окончания."),
                format!("In progress: {work}. Closing the player now interrupts it and some data will be lost. Please wait until it finishes.")
            ))
            .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            stay = ui.button(tr!("Подожду", "I will wait")).clicked();
            leave = ui
                .add(egui::Button::new(egui::RichText::new(tr!("Всё равно закрыть", "Close anyway")).color(theme::ERROR)))
                .clicked();
        });
    });

    if leave {
        app.force_close(ctx);
    } else if stay || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.dismiss_close_warning();
    }
}
