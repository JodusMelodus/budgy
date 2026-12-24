use egui::{
    Align, Button, Layout, PopupCloseBehavior, TextEdit,
    menu::{MenuButton, MenuConfig},
};
use indexmap::IndexMap;
use polars::frame::column::Column;

use crate::ui::ResponseExt as _;

pub trait UiExt {
    fn column_options(
        &mut self,
        sorting: &mut IndexMap<String, bool>,
        filtering: &mut IndexMap<String, String>,
        col: &Column,
    );
}

impl UiExt for egui::Ui {
    fn column_options(
        &mut self,
        sorting: &mut IndexMap<String, bool>,
        filtering: &mut IndexMap<String, String>,
        col: &Column,
    ) {
        let col_name = col.name().to_string();

        self.horizontal(|ui| {
            ui.strong(&col_name);

            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                MenuButton::new("🔽")
                    .config(
                        MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside),
                    )
                    .ui(ui, |ui| {
                        ui.set_width(120.0);
                        ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

                        let sort = sorting.clone();
                        let state = sort.get(&col_name);
                        let ascending = !state.unwrap_or(&false);

                        let a_to_z_state = state.is_some() && ascending;
                        ui.horizontal(|ui| {
                            ui.label("⬇️");
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                if ui
                                    .add(
                                        Button::new("A to Z")
                                            .selected(a_to_z_state)
                                            .min_size([ui.available_width(), 0.0].into()),
                                    )
                                    .point()
                                    .clicked()
                                {
                                    if a_to_z_state {
                                        sorting.shift_remove(&col_name);
                                    } else {
                                        sorting.insert(col_name.clone(), false);
                                    }
                                }
                            });
                        });

                        let z_to_a_state = state.is_some() && !ascending;
                        ui.horizontal(|ui| {
                            ui.label("⬆️");
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                if ui
                                    .add(
                                        Button::new("Z to A")
                                            .selected(z_to_a_state)
                                            .min_size([ui.available_width(), 0.0].into()),
                                    )
                                    .point()
                                    .clicked()
                                {
                                    if z_to_a_state {
                                        sorting.shift_remove(&col_name);
                                    } else {
                                        sorting.insert(col_name.clone(), true);
                                    }
                                }
                            });
                        });

                        ui.separator();

                        if let Some(filter) = filtering.get_mut(&col_name) {
                            ui.horizontal(|ui| {
                                ui.label("🔍");
                                ui.add(TextEdit::singleline(filter).hint_text("Filter..."));
                            });
                        } else {
                            filtering.insert(col_name, String::new());
                        }
                    })
                    .0
                    .point();
            });
        });
    }
}
