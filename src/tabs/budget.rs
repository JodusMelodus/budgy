use egui::{Align, Layout, vec2};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    file::BudgyFileType,
    table::TableState,
    types::BudgyError,
};

impl Budgy {
    pub fn display_budget_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Budget");
            ui.horizontal(|ui| {
                ui.weak(&self.budget.file_name);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.menu_button("Options", |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 10.0);
                        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                        ui.set_width(120.0);

                        if ui.button("Import").point().clicked() {
                            self.open_csv_file(BudgyFileType::Budget);
                        }
                        if ui
                            .checkbox(&mut self.budget.edit_mode, "Edit mode")
                            .point()
                            .changed()
                        {
                            self.summary = TableState::default();
                        }
                        if ui.button("Close").point().clicked() {
                            self.budget = TableState::default();
                        }
                    })
                    .response
                    .point();
                });
            });
            ui.separator();

            ui.scroll_area("budget", |ui| {
                if ui.display_table("budget", &mut self.budget, &self.settings.formatting)? {
                    Ok(())
                } else if ui.button("Generate Blank Budget").point().clicked() {
                    self.generate_blank_budget()
                } else {
                    Ok(())
                }
            })
        })
    }
}
