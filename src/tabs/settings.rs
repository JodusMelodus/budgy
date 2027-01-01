use crate::{
    app::Budgy,
    formatting::{CurrencyFormatting, CurrencySymbol},
    message_dialog::{
        MessageDialog as _, MessageDialogButtons, MessageDialogKind, MessageDialogResponse,
    },
    types::{BankingAgency, BudgyError},
    ui::{ResponseExt as _, UiExt as _},
    update::{UPDATE_STATUS, start_update_check},
};
use egui::{ComboBox, Theme, vec2};
use strum::IntoEnumIterator as _;

impl Budgy {
    #[expect(clippy::unnecessary_wraps)]
    pub fn display_settings(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &eframe::Frame,
    ) -> Result<(), BudgyError> {
        ui.spacing_mut().button_padding = vec2(18.0, 8.0);

        ui.tab(1.5, |ui| {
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

            ui.settings_item(
                "Clear cache",
                "Clear the stored data like budget and formatting settings",
                |ui| {
                    if ui.button("Clear").point().clicked() {
                        self.show_clear_cache_dialog = true;
                    }

                    if self.show_clear_cache_dialog {
                        match ui.message_dialog(
                            "Confirm",
                            |ui| {
                                ui.label("Are you sure you want to clear the cache?");
                            },
                            MessageDialogKind::Info,
                            MessageDialogButtons::YesCancel,
                        ) {
                            Some(MessageDialogResponse::Yes) => {
                                self.clear_cache = true;
                                self.show_clear_cache_dialog = false;
                            }
                            Some(_) => {
                                self.show_clear_cache_dialog = false;
                            }
                            None => {}
                        }
                    }
                },
            );

            ui.settings_item("Update", "Check for new updates", |ui| {
                if ui.button("Update").point().clicked() {
                    log::info!("Checking for updates...");
                    start_update_check(ui.ctx().clone());
                }
                if let Some(s) = UPDATE_STATUS
                    .lock()
                    .expect("Failed to lock UPDATE_STATUS")
                    .as_ref()
                {
                    ui.weak(s);
                }
            });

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
