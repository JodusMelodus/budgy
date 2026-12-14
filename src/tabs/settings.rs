use egui::{ComboBox, Theme, vec2};
use rfd::{MessageButtons, MessageDialogResult};
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator as _;

use crate::{
    app::{Budgy, BudgyError},
    extra_ui::{Headings as _, ResponseExt as _, SettingsItemUi as _},
    file::BudgyFileType,
    formatting::CurrencySymbol,
};

#[derive(
    Serialize, Deserialize, PartialEq, Eq, Clone, Copy, derive_more::Debug, strum::EnumIter, Default,
)]
pub enum Bank {
    #[debug("ABSA")]
    Absa,
    #[debug("Discovery Bank")]
    Discovery,
    #[default]
    #[debug("Capitec")]
    Capitec,
    #[debug("FNB")]
    Fnb,
    #[debug("GoTyme Bank")]
    GoTyme,
    #[debug("Investec")]
    Investec,
    #[debug("Nedbank")]
    Nedbank,
    #[debug("Standard Bank")]
    Standard,
}

impl Budgy {
    #[expect(clippy::unnecessary_wraps)]
    pub fn display_settings(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &eframe::Frame,
    ) -> Result<(), BudgyError> {
        ui.spacing_mut().button_padding = vec2(18.0, 6.0);

        ui.caption("General");

        ui.settings_item("Theme", "Global themed used", |ui| {
            ui.selectable_value(&mut self.theme, Theme::Light, "Light")
                .point();
            ui.selectable_value(&mut self.theme, Theme::Dark, "Dark")
                .point();
            ui.separator();
            if ui.button("System").point().clicked() {
                self.theme = ui.ctx().system_theme().unwrap_or(Theme::Dark);
            }
        });

        ui.settings_item("Import budget", "Import your existing budget", |ui| {
            if ui.button("Import").point().clicked() {
                self.open_csv_file(BudgyFileType::Budget);
            }
        });

        ui.settings_item(
            "Clear cache",
            "Clear the stored data like budget and formatting settings",
            |ui| {
                if ui.button("Clear").point().clicked() {
                    #[cfg(not(target_arch = "wasm32"))]
                    if rfd::MessageDialog::new()
                        .set_title("Confirm")
                        .set_description("Are you sure you want to clear Budgy's cache?")
                        .set_buttons(MessageButtons::OkCancel)
                        .set_parent(_frame)
                        .show()
                        == MessageDialogResult::Ok
                    {
                        self.clear_cache = true;
                    }

                    #[cfg(target_arch = "wasm32")]
                    if rfd::MessageDialog::new()
                        .set_title("Confirm")
                        .set_description("Are you sure you want to clear Budgy's cache?")
                        .set_buttons(MessageButtons::OkCancel)
                        .show()
                        == MessageDialogResult::Ok
                    {
                        self.clear_cache = true;
                    }
                }
            },
        );

        ui.settings_item(
            "Select bank",
            "Select your bank so the statements can be parsed correctly",
            |ui| {
                ComboBox::new("bank selection", "")
                    .selected_text(format!("{:?}", self.selected_bank))
                    .show_ui(ui, |ui| {
                        for bank in Bank::iter() {
                            ui.selectable_value(&mut self.selected_bank, bank, format!("{bank:?}"))
                                .point();
                            // Add icons?
                        }
                    })
                    .response
                    .point();
            },
        );

        ui.caption("Formatting");

        ui.settings_item("Currency symbol", "The currency symbol used", |ui| {
            ComboBox::new("currency symbol", "")
                .selected_text(format!("{:?}", self.formatting.symbol))
                .show_ui(ui, |ui| {
                    for symbol in CurrencySymbol::iter() {
                        ui.selectable_value(
                            &mut self.formatting.symbol,
                            symbol,
                            format!("{symbol:?}"),
                        )
                        .point();
                    }
                })
                .response
                .point();
        });

        Ok(())
    }
}
