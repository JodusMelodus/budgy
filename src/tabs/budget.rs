use crate::{
    app::Budgy,
    file::export_file,
    table::{Table, TableView},
    types::BudgyError,
    ui::{ButtonExt as _, UiExt as _},
};

impl Budgy {
    pub fn display_budget_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Budget");
            self.budget_options(ui)?;

            ui.scroll_area("budget", |ui| {
                TableView::new(&mut self.budget, &self.settings.formatting, "budget")
                    .show(ui, &self.edit_mode)
            })
        })
    }

    fn budget_options(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.table_options(|ui| {
            if ui.icon_button("📥", "Import").clicked() {
                self.import_file();
            }

            if ui.icon_button("📤", "Export").clicked() {
                if self.budget.name.is_empty() {
                    self.budget.name = "budget.csv".to_owned();
                }
                export_file(&self.tx, &self.budget)?;
            }
            if ui.icon_button("➕", "Generate budget").clicked() {
                self.generate_blank_budget()?;
            }
            ui.separator();
            if ui.icon_toggle("✏️", "Edit", &mut self.edit_mode).changed() {
                self.summary = Table::default();
            }
            ui.separator();
            if ui.icon_button("❌", "Close").clicked() {
                self.budget = Table::default();
                self.summary = Table::default();
            }

            Ok(())
        })
    }
}
