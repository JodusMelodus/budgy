use egui::{Align, ComboBox, Layout, Theme, vec2};
use rfd::{MessageButtons, MessageDialogResult};
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator as _;

use crate::{
    app::{Budgy, BudgyError},
    extra_ui::Title as _,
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

        ui.title("Settings");
        ui.separator();

        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.selectable_value(&mut self.theme, Theme::Light, "Light");
                ui.selectable_value(&mut self.theme, Theme::Dark, "Dark");
                ui.separator();
                if ui.button("System").clicked() {
                    self.theme = ui.ctx().system_theme().unwrap_or(Theme::Dark);
                }

                ui.vertical(|ui| {
                    ui.title("Theme");
                    ui.label("Select your preferred theme");
                });
            });
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Import").clicked() {
                    self.open_csv_file(BudgyFileType::Budget);
                }

                ui.vertical(|ui| {
                    ui.title("Import Budget");
                    ui.label("Import your existing budget");
                });
            });
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Clear").clicked() {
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

                ui.vertical(|ui| {
                    #[cfg(not(target_arch = "wasm32"))]
                    ui.title("Clear application cache");
                    #[cfg(target_arch = "wasm32")]
                    ui.title("Clear browser cache");
                    ui.label("Clear the stored data in your cache. Like your budget.");
                });
            });
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ComboBox::new("bank selection", "")
                    .selected_text(format!("{:?}", self.selected_bank))
                    .show_ui(ui, |ui| {
                        for bank in Bank::iter() {
                            ui.selectable_value(&mut self.selected_bank, bank, format!("{bank:?}"));

                            // Add icons?
                        }
                    });

                ui.vertical(|ui| {
                    ui.title("Select bank");
                    ui.label("Select your bank so that Budgy can parse the statement correctly");
                });
            });
        });

        ui.separator();

        ui.title("Formatting");
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ComboBox::new("currency symbol", "")
                    .selected_text(format!("{:?}", self.formatting.symbol))
                    .show_ui(ui, |ui| {
                        for symbol in CurrencySymbol::iter() {
                            ui.selectable_value(
                                &mut self.formatting.symbol,
                                symbol,
                                format!("{symbol:?}"),
                            );
                        }
                    });

                ui.vertical(|ui| {
                    ui.title("Currency symbol");
                    ui.label("The currency symbol you would like to use everywhere");
                });
            });
        });

        Ok(())
    }
}
