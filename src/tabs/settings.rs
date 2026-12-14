use egui::{ComboBox, Theme, vec2};
use rfd::{MessageButtons, MessageDialogResult};
use strum::IntoEnumIterator as _;

use crate::{
    app::Budgy,
    extra_ui::{Headings as _, ResponseExt as _, SettingsItemUi as _},
    file::BudgyFileType,
    formatting::{CurrencyFormatting, CurrencySymbol},
    types::{BankingAgency, BudgyError},
};

impl Budgy {
    #[expect(clippy::unnecessary_wraps)]
    pub fn display_settings(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &eframe::Frame,
    ) -> Result<(), BudgyError> {
        ui.spacing_mut().button_padding = vec2(18.0, 6.0);

        let rect = ui.ctx().content_rect();
        let is_portrait = rect.width() < rect.height();

        ui.vertical_centered(|ui| {
            if !is_portrait {
                ui.set_width(ui.available_width() / 1.5);
            }

            ui.caption("General");

            ui.settings_item("Theme", "Global themed used", |ui| {
                ui.selectable_value(&mut self.settings.theme, Theme::Light, "Light")
                    .point();
                ui.selectable_value(&mut self.settings.theme, Theme::Dark, "Dark")
                    .point();
                ui.separator();
                if ui.button("System").point().clicked() {
                    self.settings.theme = ui.ctx().system_theme().unwrap_or(Theme::Dark);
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

            ui.caption("Formatting");

            ui.settings_item(
                "Select bank",
                "Select your bank so the statements can be parsed correctly",
                |ui| {
                    ComboBox::new("bank selection", "")
                        .selected_text(format!("{:?}", self.settings.banking_agency))
                        .show_ui(ui, |ui| {
                            for bank in BankingAgency::iter() {
                                ui.selectable_value(
                                    &mut self.settings.banking_agency,
                                    bank,
                                    format!("{bank:?}"),
                                )
                                .point();
                                // Add icons?
                            }
                        })
                        .response
                        .point();
                },
            );

            ui.settings_item("Currency symbol", "The currency symbol used", |ui| {
                ComboBox::new("currency symbol", "")
                    .selected_text(format!("{:?}", self.settings.formatting.symbol))
                    .show_ui(ui, |ui| {
                        for symbol in CurrencySymbol::iter() {
                            ui.selectable_value(
                                &mut self.settings.formatting.symbol,
                                symbol,
                                format!("{symbol:?}"),
                            )
                            .point();
                        }
                    })
                    .response
                    .point();
            });

            ui.vertical_centered(|ui| {
                if ui.button("Reset to defauls").point().clicked() {
                    self.settings.banking_agency = BankingAgency::default();
                    self.settings.formatting = CurrencyFormatting::default();
                    self.settings.theme = ui.ctx().system_theme().unwrap_or(Theme::Dark);
                }
            });
        });

        Ok(())
    }
}
