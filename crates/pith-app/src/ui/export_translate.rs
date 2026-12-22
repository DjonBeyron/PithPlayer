//! Окно выгрузки: перевод на русский не получился — что делать дальше.

use crate::app::Decision;
use crate::theme;
use crate::tr;

/// Что нажали: решение по переводу либо открыть «Интеграции» за ключом.
pub(super) enum Choice {
    Decide(Decision),
    OpenIntegrations,
}

pub(super) fn show_problem(
    ui: &mut egui::Ui,
    reason: &str,
    missing: usize,
    has_subs: bool,
) -> Option<Choice> {
    ui.label(
        egui::RichText::new(tr!(
            "Перевод на русский не получился",
            "The Russian translation did not work"
        ))
        .color(theme::ERROR)
        .size(15.0)
        .strong(),
    );
    ui.add_space(6.0);

    ui.add(egui::Label::new(egui::RichText::new(reason).color(theme::TEXT_PRIMARY)).wrap());
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(tr!(
            format!("Записей без перевода: {missing}"),
            format!("Records without a translation: {missing}")
        ))
        .color(theme::TEXT_SECONDARY)
        .size(12.0),
    );

    ui.add_space(10.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(if has_subs {
                tr!(
                    "«Пропустить» возьмёт перевод из русских субтитров по тому же времени, что у закладки.",
                    "«Skip» takes the translation from the Russian subtitles at the same time as the bookmark."
                )
            } else {
                tr!(
                    "Русских субтитров не найдено: если пропустить, записи уйдут без перевода.",
                    "No Russian subtitles found: if you skip, the records go without a translation."
                )
            })
            .color(theme::PANEL_MUTED)
            .size(12.0),
        )
        .wrap(),
    );

    ui.add_space(12.0);

    let mut choice = None;

    ui.horizontal_wrapped(|ui| {
        if ui.button(tr!("Повторить", "Retry")).clicked() {
            choice = Some(Choice::Decide(Decision::Retry));
        }
        if ui.button(tr!("Пропустить", "Skip")).clicked() {
            choice = Some(Choice::Decide(Decision::Subtitles));
        }
        if ui.button(tr!("Отмена", "Cancel")).clicked() {
            choice = Some(Choice::Decide(Decision::Cancel));
        }
        if ui.button(tr!("Интеграции…", "Integrations…")).clicked() {
            choice = Some(Choice::OpenIntegrations);
        }
    });

    choice
}
