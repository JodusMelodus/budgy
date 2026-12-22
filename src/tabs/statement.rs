use egui::{Align, Button, Color32, Layout, RichText, vec2};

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
            self.statement_options(ui);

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

    fn statement_options(&mut self, ui: &mut egui::Ui) {
        ui.table_options(|ui| {
            if ui
                .button(RichText::new("📥").size(15.0))
                .on_hover_text("Import")
                .point()
                .clicked()
            {
                self.import_file(TableKind::Statement);
            }
            ui.separator();
            if ui
                .toggle_value(
                    &mut self.statement.edit_mode,
                    RichText::new("✏️").size(15.0),
                )
                .on_hover_text("Edit")
                .point()
                .changed()
            {
                self.summary = Table::default();
            }
            ui.separator();
            if ui
                .button(RichText::new("❌").size(15.0))
                .on_hover_text("Close")
                .point()
                .clicked()
            {
                self.statement = Table::default();
                self.summary = Table::default();
            }

            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.weak(&self.statement.name);
            });
        });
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
