use crate::{
    formatting::{CurrencyFormat as _, CurrencyFormatting},
    table::Table,
    types::BudgyError,
};
use egui::{
    Align, Button, CursorIcon, Layout, Margin, PopupCloseBehavior, RichText, TextEdit,
    menu::{MenuButton, MenuConfig},
};
use indexmap::IndexMap;
use polars::{
    chunked_array::ops::SortMultipleOptions,
    datatypes::{AnyValue, DataType},
    frame::{DataFrame, column::Column},
    lazy::{
        dsl::{col, lit},
        frame::IntoLazy as _,
    },
};

pub trait UiExt {
    fn title(&mut self, text: impl Into<String>) -> egui::Response;
    fn caption(&mut self, text: impl Into<String>) -> egui::Response;
    fn display_table(
        &mut self,
        id_salt: &str,
        table: &mut Table,
        format: &CurrencyFormatting,
    ) -> Result<bool, BudgyError>;
    fn settings_item<R>(
        &mut self,
        title: &str,
        description: &str,
        add_contents: impl FnOnce(&mut Self) -> R,
    );
    fn tab<R>(&mut self, scale: f32, add_contents: impl FnOnce(&mut Self) -> R) -> R;
    fn scroll_area<R>(&mut self, id_salt: &str, add_contents: impl FnOnce(&mut Self) -> R) -> R;
    fn table_options<R>(&mut self, add_contents: impl FnOnce(&mut Self) -> R) -> R;
}

trait UiExtPrivate {
    fn column_options(
        &mut self,
        sorting: &mut IndexMap<String, bool>,
        filtering: &mut IndexMap<String, String>,
        col: &Column,
    );
}

pub trait ResponseExt {
    fn point(self) -> Self;
}

impl UiExt for egui::Ui {
    fn title(&mut self, text: impl Into<String>) -> egui::Response {
        self.heading(RichText::new(text).strong())
    }

    fn caption(&mut self, text: impl Into<String>) -> egui::Response {
        self.vertical_centered(|ui| ui.heading(RichText::new(text).strong()));
        self.separator()
    }

    fn display_table(
        &mut self,
        id_salt: &str,
        table: &mut Table,
        format: &CurrencyFormatting,
    ) -> Result<bool, BudgyError> {
        let mut commits = Vec::new();

        let Some(mut df) = table.df.clone() else {
            return Ok(false);
        };

        for (column, sort) in &table.sorting {
            df.sort_in_place(
                [column],
                SortMultipleOptions::default().with_order_descending(*sort),
            )
            .expect("Sorting failed");
        }

        let mut lf = df.lazy();
        for (column, filter) in &table.filter {
            lf = lf
                .with_column(col(column).cast(DataType::String))
                .filter(col(column).str().contains_literal(lit(filter.clone())));
        }
        df = lf.collect()?;

        let height = df.height();
        let columns = df.get_columns();
        let edit_mode = table.edit_mode;
        let buffers = &mut table.edits;

        self.spacing_mut().item_spacing = egui::vec2(16.0, 8.0);

        egui_extras::TableBuilder::new(self)
            .id_salt(id_salt)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(egui_extras::Column::auto(), columns.len())
            .header(20.0, |mut header| {
                for col in columns {
                    header.col(|ui| {
                        ui.column_options(&mut table.sorting, &mut table.filter, col);
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, height, |mut row| {
                    let row_idx = row.index();

                    for (col_idx, column) in columns.iter().enumerate() {
                        row.col(|ui| {
                            let value = column.get(row_idx).unwrap_or(AnyValue::Null);

                            if edit_mode {
                                let buf = buffers
                                    .entry((row_idx, col_idx))
                                    .or_insert_with(|| value.str_value().to_string());

                                if ui.text_edit_singleline(buf).lost_focus() {
                                    commits.push((row_idx, col_idx, buf.clone()));
                                }
                            } else if let AnyValue::Float64(v) = value {
                                ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                                    if v == 0.0 {
                                        ui.weak(v.as_currency(format));
                                    } else {
                                        ui.label(v.as_currency(format));
                                    }
                                });
                            } else {
                                ui.label(value.str_value());
                            }
                        });
                    }
                });
            });

        if let Some(df) = &mut table.df {
            for (r, c, text) in commits {
                table.edits.remove(&(r, c));
                apply_edit(df, r, c, &text)?;
            }
        }

        Ok(true)
    }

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

    fn tab<R>(&mut self, scale: f32, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        let rect = self.ctx().content_rect();
        let is_portrait = rect.width() < rect.height();

        self.vertical_centered(|ui| {
            let width = if is_portrait {
                ui.available_width()
            } else {
                ui.available_width() / scale
            };

            ui.allocate_ui_with_layout(
                egui::vec2(width, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(width);
                    add_contents(ui)
                },
            )
            .inner
        })
        .inner
    }

    fn scroll_area<R>(&mut self, id_salt: &str, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        egui::ScrollArea::both()
            .content_margin(Margin::same(10))
            .id_salt(id_salt)
            .show(self, |ui| add_contents(ui))
            .inner
    }

    fn table_options<R>(&mut self, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        let result = self
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
                ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

                add_contents(ui)
            })
            .inner;
        self.separator();
        result
    }
}

impl UiExtPrivate for egui::Ui {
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

impl ResponseExt for egui::Response {
    fn point(self) -> Self {
        self.on_hover_cursor(CursorIcon::PointingHand)
    }
}

fn apply_edit(df: &mut DataFrame, row: usize, col: usize, text: &str) -> Result<(), BudgyError> {
    let column = &df.get_columns()[col];
    let new = match column.dtype() {
        DataType::Float64 => {
            let mut v: Vec<Option<f64>> = column.f64()?.iter().collect();
            v[row] = text.trim().parse().ok();
            Column::new(column.name().clone(), v)
        }
        DataType::String => {
            let mut v: Vec<Option<String>> =
                column.str()?.iter().map(|s| s.map(str::to_owned)).collect();
            v[row] = Some(text.to_owned());
            Column::new(column.name().clone(), v)
        }
        _ => return Ok(()),
    };
    df.replace_column(col, new)?;
    Ok(())
}
