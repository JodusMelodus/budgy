use egui::{KeyboardShortcut, RichText, Ui};
use polars::datatypes::AnyValue;

pub trait Title {
    fn title(&mut self, text: impl Into<String>) -> egui::Response;
}

impl Title for egui::Ui {
    fn title(&mut self, text: impl Into<String>) -> egui::Response {
        self.heading(RichText::new(text).strong())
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
        self.add(button)
    }
}

pub trait DataFrameUi {
    fn display_dataframe(&mut self, id_salt: &str, df: &polars::frame::DataFrame);
}

impl DataFrameUi for egui::Ui {
    fn display_dataframe(&mut self, id_salt: &str, df: &polars::frame::DataFrame) {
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
                                    ui.label(value.str_value());
                                });
                            }
                        });
                    });
            });
    }
}
