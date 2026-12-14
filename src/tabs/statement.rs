use egui::{Button, Color32};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    file::BudgyFileType,
    types::{BankingAgency, BudgyError},
};

impl Budgy {
    pub fn display_statement_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.title("Statement");
            ui.separator();

            if let Some(df) = &self.statement_df {
                ui.display_dataframe("statement", df, &self.settings.formatting);
            } else if let Some(lf) = self.statement_lf.clone() {
                self.statement_df = Some(lf.collect()?);
            } else {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 10.0);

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
                    self.open_csv_file(BudgyFileType::Statement);
                }
            }

            Ok(())
        })
    }

    fn capitec_steps(ui: &mut egui::Ui) {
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
    }
}
