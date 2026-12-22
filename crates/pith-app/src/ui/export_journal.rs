//! Журнал в окне выгрузки: строки с цветной меткой источника.

use crate::app::{LogKind, LogLine, PithApp};
use crate::theme;
use crate::tr;

/// Журнал работы: что случилось и откуда взято значение.
///
/// Виден прямо в окне, а не только в файле журнала плеера: тому, кто нажал
/// кнопку, важно знать, взялось слово из памяти или поехало в сеть, — и знать
/// сразу. Прокрутка держится у конца: интересно всегда последнее.
///
/// Каждая строка помечена слева и покрашена по источнику: зелёное нашлось
/// в первом словаре, жёлтое — во втором, красное не нашлось нигде, синее —
/// взято из памяти, ничего не спрашивали. Цвет здесь не украшение: главный
/// вопрос к журналу — ходил ли плеер в сеть, и ответ должен читаться сразу.
pub(super) fn show_journal(app: &mut PithApp, ui: &mut egui::Ui, lines: &[LogLine]) {
    if lines.is_empty() {
        return;
    }

    ui.add_space(12.0);

    let mut copy = false;

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr!("Журнал", "Journal"))
                .color(theme::TEXT_SECONDARY)
                .size(12.0),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            copy = ui
                .add(
                    egui::Button::new(
                        egui::RichText::new(tr!("Скопировать", "Copy"))
                            .color(theme::DIALOG_LABEL)
                            .size(11.0),
                    )
                    .fill(theme::DIALOG_FIELD)
                    .corner_radius(crate::ui::dialog::CARD_RADIUS),
                )
                .on_hover_text(tr!(
                    "Весь журнал в буфер обмена",
                    "The whole journal to the clipboard"
                ))
                .clicked();
        });
    });

    ui.add_space(4.0);

    egui::Frame::NONE
        .fill(theme::DIALOG_CARD)
        .corner_radius(crate::ui::dialog::CARD_RADIUS)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 20.0);

            egui::ScrollArea::vertical()
                .max_height(JOURNAL_HEIGHT)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in lines {
                        show_line(ui, line);
                    }
                });
        });

    if copy {
        let text: Vec<String> = lines.iter().map(LogLine::plain).collect();

        app.copy_text_to_clipboard(&text.join("\r\n"));
    }
}

/// Одна строка журнала: метка слева, текст справа.
fn show_line(ui: &mut egui::Ui, line: &LogLine) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;

        // Метка постоянной ширины — журнал читается столбцом.
        ui.allocate_ui_with_layout(
            egui::vec2(TAG_WIDTH, ui.available_height()),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.label(
                    egui::RichText::new(line.kind.tag())
                        .color(tag_color(line.kind))
                        .monospace()
                        .size(11.0),
                );
            },
        );

        ui.add(
            egui::Label::new(
                egui::RichText::new(&line.text)
                    .color(text_color(line.kind))
                    .monospace()
                    .size(11.0),
            )
            .wrap(),
        );
    });
}

/// Цвет метки.
fn tag_color(kind: LogKind) -> egui::Color32 {
    match kind {
        LogKind::Step => theme::DIALOG_MUTED,
        LogKind::Memory => theme::ACCENT,
        LogKind::First | LogKind::Done => theme::ACTOR_MARK,
        LogKind::Second => theme::PANEL_ACCENT,
        LogKind::Missing | LogKind::Failed => theme::ERROR,
    }
}

/// Цвет самого текста — тише метки, чтобы столбец меток читался первым.
fn text_color(kind: LogKind) -> egui::Color32 {
    match kind {
        LogKind::Missing | LogKind::Failed => theme::ERROR,
        LogKind::Done => theme::ACTOR_MARK,
        _ => theme::DIALOG_TEXT,
    }
}

/// Ширина столбца меток: столько занимает самая длинная — «wooordhunt».
const TAG_WIDTH: f32 = 74.0;

/// Сколько места отдано журналу.
const JOURNAL_HEIGHT: f32 = 190.0;
