use std::collections::HashMap;

use egui::{Align, Layout};
use polars::{
    chunked_array::ops::SortMultipleOptions,
    datatypes::{AnyValue, DataType},
    frame::column::Column,
    lazy::{
        dsl::{col, lit},
        frame::IntoLazy as _,
    },
};

use crate::{
    formatting::{CurrencyFormat as _, CurrencyFormatting},
    table::{header::UiExt as _, model::Table},
    types::BudgyError,
    ui::UiExt as _,
};

pub struct TableView<'a> {
    table: &'a mut Table,
    format: &'a CurrencyFormatting,
    id_salt: &'a str,

    edits: HashMap<(usize, usize), String>,
}

impl<'a> TableView<'a> {
    pub fn new(table: &'a mut Table, format: &'a CurrencyFormatting, id_salt: &'a str) -> Self {
        Self {
            table,
            format,
            id_salt,

            edits: HashMap::new(),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, edit_mode: &bool) -> Result<(), BudgyError> {
        let mut commits = Vec::new();

        for (column, sort) in &self.table.sorting {
            self.table.df.sort_in_place(
                [column],
                SortMultipleOptions::default().with_order_descending(*sort),
            )?;
        }

        let mut lf = self.table.df.clone().lazy();
        for (column, filter) in &self.table.filter {
            lf = lf
                .with_column(col(column).cast(DataType::String))
                .filter(col(column).str().contains_literal(lit(filter.clone())));
        }
        self.table.df = lf.collect()?;

        let height = self.table.df.height();
        let cols = self.table.df.columns(self.table.column_filter.clone())?;
        let columns: &[&Column] = &cols;

        ui.spacing_mut().item_spacing = egui::vec2(16.0, 8.0);

        ui.scroll_area(self.id_salt, |ui| {
            egui_extras::TableBuilder::new(ui)
                .id_salt(self.id_salt)
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .columns(egui_extras::Column::auto(), columns.len())
                .header(20.0, |mut header| {
                    for col in columns {
                        header.col(|ui| {
                            ui.column_options(&mut self.table.sorting, &mut self.table.filter, col);
                        });
                    }
                })
                .body(|body| {
                    body.rows(22.0, height, |mut row| {
                        let row_idx = row.index();

                        for (col_idx, column) in columns.iter().enumerate() {
                            row.col(|ui| {
                                let value = column.get(row_idx).unwrap_or(AnyValue::Null);

                                if *edit_mode {
                                    let buf = self
                                        .edits
                                        .entry((row_idx, col_idx))
                                        .or_insert_with(|| value.str_value().to_string());

                                    if ui.text_edit_singleline(buf).lost_focus() {
                                        commits.push((row_idx, col_idx, buf.clone()));
                                    }
                                } else if let AnyValue::Float64(v) = value {
                                    ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                                        if v == 0.0 {
                                            ui.weak(v.as_currency(self.format));
                                        } else {
                                            ui.label(v.as_currency(self.format));
                                        }
                                    });
                                } else {
                                    ui.label(value.str_value());
                                }
                            });
                        }
                    });
                });
        });

        for (r, c, text) in commits {
            self.edits.remove(&(r, c));
            self.table.apply_edit(r, c, &text)?;
        }
        Ok(())
    }
}
