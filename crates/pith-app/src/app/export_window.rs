//! Место окна выгрузки между запусками.

use super::PithApp;

impl PithApp {
    /// Ставит окно выгрузки туда, где оно стояло в прошлый раз.
    ///
    /// Только при показе: дальше размером и положением распоряжается
    /// пользователь.
    pub fn place_export_window(
        &mut self,
        builder: egui::ViewportBuilder,
        default_size: [f32; 2],
    ) -> egui::ViewportBuilder {
        let saved = self.settings.export_window;
        let Some(dialog) = self.export.as_mut() else {
            return builder;
        };

        super::child_window::place(builder, saved, default_size, &mut dialog.placed)
    }

    /// Запоминает, куда окно перетащили. На диск ляжет при закрытии.
    pub fn track_export_window(&mut self, ctx: &egui::Context) {
        if let Some(geometry) = super::child_window::geometry(ctx) {
            self.settings.export_window = Some(geometry);
        }
    }
}
