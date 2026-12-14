use egui::{Align, CursorIcon, KeyboardShortcut, Layout, RichText, Ui};
use polars::datatypes::AnyValue;

use crate::formatting::{CurrencyFormat as _, CurrencyFormatting};

pub trait Headings {
    fn title(&mut self, text: impl Into<String>) -> egui::Response;
    fn caption(&mut self, text: impl Into<String>) -> egui::Response;
}

impl Headings for egui::Ui {
    fn title(&mut self, text: impl Into<String>) -> egui::Response {
        self.heading(RichText::new(text).strong())
    }

    fn caption(&mut self, text: impl Into<String>) -> egui::Response {
        self.vertical_centered(|ui| ui.heading(RichText::new(text).strong()));
        self.separator()
    }
}

pub trait ShortcutUi {
    fn button_with_shortcut(
        &mut self,
        text: impl Into<egui::WidgetText>,
        shortcut: KeyboardShortcut,
    ) -> egui::Response;
}

impl ShortcutUi for Ui {
    fn button_with_shortcut(
        &mut self,
        text: impl Into<egui::WidgetText>,
        shortcut: KeyboardShortcut,
    ) -> egui::Response {
        let button = egui::Button::new(text).shortcut_text(self.ctx().format_shortcut(&shortcut));
        self.add(button).point()
    }
}

pub trait DataFrameUi {
    fn display_dataframe(
        &mut self,
        id_salt: &str,
        df: &polars::frame::DataFrame,
        format: &CurrencyFormatting,
    );
}

impl DataFrameUi for egui::Ui {
    fn display_dataframe(
        &mut self,
        id_salt: &str,
        df: &polars::frame::DataFrame,
        format: &CurrencyFormatting,
    ) {
        let height = df.height();
        let columns = df.get_columns();

        egui::ScrollArea::horizontal()
            .id_salt(id_salt)
            .show(self, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(16.0, 8.0);

                egui_extras::TableBuilder::new(ui)
                    .id_salt(id_salt)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .columns(egui_extras::Column::auto(), columns.len())
                    .header(20.0, |mut header| {
                        for col in columns {
                            header.col(|ui| {
                                ui.strong(col.name().as_str());
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(22.0, height, |mut row| {
                            let row_idx = row.index();

                            for column in columns {
                                row.col(|ui| {
                                    let value = column.get(row_idx).unwrap_or(AnyValue::Null);

                                    if let AnyValue::Float64(v) = value {
                                        ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                                            ui.label(v.as_currency(format));
                                        });
                                    } else {
                                        ui.label(value.str_value());
                                    }
                                });
                            }
                        });
                    });
            });
    }
}

pub trait SettingsItemUi {
    fn settings_item<R>(
        &mut self,
        title: &str,
        description: &str,
        add_contents: impl FnOnce(&mut Self) -> R,
    );
}

impl SettingsItemUi for egui::Ui {
    fn settings_item<R>(
        &mut self,
        title: &str,
        description: &str,
        add_contents: impl FnOnce(&mut Self) -> R,
    ) {
        self.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                add_contents(ui);

                ui.vertical(|ui| {
                    ui.title(title);
                    ui.label(description);
                });
            });
        });
        self.separator();
    }
}

pub trait ResponseExt {
    fn point(self) -> Self;
}

impl ResponseExt for egui::Response {
    fn point(self) -> Self {
        self.on_hover_cursor(CursorIcon::PointingHand)
    }
}
