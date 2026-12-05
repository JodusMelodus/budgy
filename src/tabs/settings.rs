use std::fs;

use egui::{Align, Layout, Theme, vec2};

use crate::{
    app::{Budgy, BudgyError},
    extra_ui::Title as _,
    file::BudgyFileType,
};

impl Budgy {
    #[expect(clippy::unnecessary_wraps)]
    pub fn display_settings(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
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
                if ui.button("Generate").clicked() {
                    panic!("Blank budget generation is not implemented");
                }

                ui.vertical(|ui| {
                    ui.title("Generate Blank Budget");
                    ui.label("Generate a blank budget from your statement");
                });
            });
        });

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

        Ok(())
    }
}
