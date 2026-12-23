use crate::{
    app::Budgy,
    file::export_file,
    table::{Table, TableKind, TableView},
    types::BudgyError,
    ui::{ResponseExt as _, UiExt as _},
};
use egui::{Align, Layout, RichText};

impl Budgy {
    pub fn display_budget_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Budget");
            self.budget_options(ui)?;

            ui.scroll_area("budget", |ui| {
                if self.budget.df.is_empty() {
                    if ui.button("Generate Blank Budget").point().clicked() {
                        self.generate_blank_budget()?;
                    }
                } else {
                    TableView::new(&mut self.budget, &self.settings.formatting, "budget")
                        .show(ui, &self.edit_mode)?;
                }
                Ok(())
            })
        })
    }

    fn budget_options(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.table_options(|ui| {
            if ui
                .button(RichText::new("📥").size(15.0))
                .on_hover_text("Import")
                .point()
                .clicked()
            {
                self.import_file(TableKind::Budget);
            }
            if ui
                .button(RichText::new("📤").size(15.0))
                .on_hover_text("Export")
                .point()
                .clicked()
            {
                if self.budget.name.is_empty() {
                    self.budget.name = "budget.csv".to_owned();
                }
                export_file(&self.tx, &self.budget)?;
            }
            ui.separator();
            if ui
                .toggle_value(&mut self.edit_mode, RichText::new("✏️").size(15.0))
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
                self.budget = Table::default();
                self.summary = Table::default();
            }

            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.weak(&self.budget.name);
            });

            Ok(())
        })
    }
}
