use crate::{
    app::Budgy,
    message_dialog::{
        MessageDialog as _, MessageDialogButtons, MessageDialogKind, MessageDialogResponse,
    },
    table::{Table, TableView},
    tabs::column_filter,
    types::BudgyError,
    ui::{ButtonExt as _, UiExt as _},
};
use egui::{Button, vec2};

impl Budgy {
    pub fn display_statement_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Statement");
            self.statement_options(ui);

            if self.show_statement_help
                && matches!(
                    ui.message_dialog(
                        "Statement Help",
                        Self::capitec_steps,
                        MessageDialogKind::Info,
                        MessageDialogButtons::Ok,
                    ),
                    Some(MessageDialogResponse::Ok)
                )
            {
                self.show_statement_help = false;
            }

            TableView::new(&mut self.statement, &self.settings.formatting, "statement")
                .show(ui, &self.edit_mode)?;

            Ok(())
        })
    }

    fn statement_options(&mut self, ui: &mut egui::Ui) {
        ui.table_options(|ui| {
            if ui.icon_button("📥", "Import").clicked() {
                self.import_file();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                if ui.icon_button("❌", "Close").clicked() {
                    self.statement = Table::default();
                    self.summary = Table::default();
                }
                if ui.icon_button("❔", "Help").clicked() {
                    self.show_statement_help = true;
                }
                ui.separator();
                column_filter(ui, &mut self.statement);
                if ui.icon_toggle("✏️", "Edit", &mut self.edit_mode).changed() {
                    self.summary = Table::default();
                }
            });
        });
    }

    fn capitec_steps(ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(5.0, 10.0);
        ui.title("Capitec");
        ui.heading("Mobile Banking");
        ui.label(
            "• Open your Capitec Banking app and navigate to the account you'd like to budget for",
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("• Click on the");
            ui.add_enabled(false, Button::new("Statement >"));
            ui.label("button")
        });
        ui.label("• Select your date range (ideally the last month)");
        ui.horizontal_wrapped(|ui| {
            ui.label("• Click on the");
            ui.add_enabled(false, Button::new("Export CSV"));
            ui.label("button to export your statement as a CSV file");
        });
        ui.label("• Import your exported statement using the button below");

        ui.heading("Online Banking");
        ui.label("• Sign in to Capitec Online Banking");
        ui.label("• Select the account you wish to budget for");
        ui.horizontal_wrapped(|ui| {
            ui.label("• Scroll down to the bottom and click on");
            ui.link("View the transaction history for this account >")
                .clicked();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("• Scroll down to the bottom and click on");
            ui.link("Download the transaction history >").clicked();
        });
        ui.label("• Download the transaction history");
        ui.label("• Choose the CSV option when prompted and press download");
    }
}
