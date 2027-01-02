use egui::{
    PopupCloseBehavior, RichText,
    menu::{MenuButton, MenuConfig},
};

use crate::{table::Table, ui::ResponseExt as _};

mod budget;
mod settings;
mod statement;
mod summary;

#[derive(
    serde::Serialize,
    serde::Deserialize,
    smart_default::SmartDefault,
    PartialEq,
    Eq,
    derive_more::Debug,
    strum::EnumIter,
    strum::Display,
)]
pub enum Tabs {
    #[default]
    #[debug("Statement")]
    #[strum(to_string = "📄")]
    Statement,
    #[debug("Budget")]
    #[strum(to_string = "💳")]
    Budget,
    #[debug("Summary")]
    #[strum(to_string = "📨")]
    Summary,
    #[debug("Settings")]
    #[strum(to_string = "⚙️")]
    Settings,
}

pub fn column_filter(ui: &mut egui::Ui, table: &mut Table) {
    let columns = table
        .df
        .get_column_names()
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<String>>();

    if columns.is_empty() {
        return;
    }

    MenuButton::new(RichText::new("🔽").size(15.0))
        .config(MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside))
        .ui(ui, |ui| {
            for column_name in columns {
                let mut checked = table.column_filter.contains(&column_name);
                if ui.checkbox(&mut checked, &column_name).point().changed() {
                    if checked {
                        table.column_filter.push(column_name);
                    } else {
                        table.column_filter.retain(|c| *c != column_name);
                    }
                }
            }
        })
        .0
        .point()
        .on_hover_text("Filter displayed columns");
}
