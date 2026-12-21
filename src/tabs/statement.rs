use egui::{Align, Button, Color32, Layout, vec2};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    table::{Table, TableKind},
    types::{BankingAgency, BudgyError},
};

impl Budgy {
    pub fn display_statement_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Statement");
            ui.horizontal(|ui| {
                ui.weak(&self.statement.name);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.menu_button("Options", |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 10.0);
                        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                        ui.set_width(120.0);

                        if ui.button("Import").point().clicked() {
                            self.import_file(TableKind::Statement);
                        }
                        ui.separator();
                        if ui
                            .checkbox(&mut self.statement.edit_mode, "Edit mode")
                            .point()
                            .changed()
                        {
                            self.summary = Table::default();
                        }
                        ui.separator();
                        if ui.button("Close").point().clicked() {
                            self.statement = Table::default();
                            self.summary = Table::default();
                        }
                    })
                    .response
                    .point();
                });
            });
            ui.separator();

            ui.scroll_area("statement", |ui| {
                if ui.display_table("statement", &mut self.statement, &self.settings.formatting)? {
                    Ok::<(), BudgyError>(())
                } else {
                    ui.spacing_mut().item_spacing = vec2(5.0, 10.0);

                    match self.settings.banking_agency {
                        BankingAgency::Capitec => Self::capitec_steps(ui),
                        _ => {
                            ui.colored_label(
                                Color32::DARK_RED,
                                format!("{:?} is not yet supported", self.settings.banking_agency),
                            );
                        }
                    }

                    if self.settings.banking_agency == BankingAgency::Capitec
                        && ui.button("Import Statement").point().clicked()
                    {
                        ui.separator();
                        self.import_file(TableKind::Statement);
                    }
                    Ok(())
                }
            })
        })
    }

    fn capitec_steps(ui: &mut egui::Ui) {
        ui.title("Capitec");
        ui.heading("Mobile Banking");
        ui.label(
            "• Open your Capitec Banking app and navigate to the account you'd like to budget for",
        );
        ui.horizontal(|ui| {
            ui.label("• Click on the");
            ui.add_enabled(false, Button::new("Statement >"));
            ui.label("button")
        });
        ui.label("• Select your date range (ideally the last month)");
        ui.horizontal(|ui| {
            ui.label("• Click on the");
            ui.add_enabled(false, Button::new("Export CSV"));
            ui.label("button to export your statement as a CSV file");
        });
        ui.label("• Import your exported statement using the button below");

        ui.heading("Online Banking");
        ui.label("• Sign in to Capitec Online Banking");
        ui.label("• Select the account you wish to budget for");
        ui.horizontal(|ui| {
            ui.label("• Scroll down to the bottom and click on");
            ui.link("View the transaction history for this account >")
                .clicked();
        });
        ui.horizontal(|ui| {
            ui.label("• Scroll down to the bottom and click on");
            ui.link("Download the transaction history >").clicked();
        });
        ui.label("• Download the transaction history");
        ui.label("• Choose the CSV option when prompted and press download");
    }
}
