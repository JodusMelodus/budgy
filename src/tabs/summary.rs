use egui::{Align, Layout, vec2};
use polars::{
    chunked_array::ops::SortMultipleOptions,
    datatypes::DataType,
    lazy::{
        dsl::{col, concat, lit},
        frame::IntoLazy as _,
    },
    prelude::UnionArgs,
};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    table::{Table, TableKind},
    types::BudgyError,
};
impl Budgy {
    pub fn display_summary_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Summary");
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.menu_button("Options", |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 10.0);
                    ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                    ui.set_width(120.0);

                    if ui.button("Import").point().clicked() {
                        self.import_file(TableKind::Summary);
                    }
                    if ui.button("Export").point().clicked() {
                        if self.summary.name.is_empty() {
                            self.summary.name = "summary.csv".to_owned();
                        }

                        self.export_file(&self.summary);
                    }
                })
                .response
                .point();
            });
            ui.separator();

            ui.scroll_area("summary", |ui| {
                if self.summary.df.is_none() {
                    ui.spacing_mut().item_spacing = vec2(5.0, 10.0);

                    ui.horizontal(|ui| {
                        ui.label("• If you have a previous summary import it here:");
                        if ui.button("Load previous summary").point().clicked() {
                            self.import_file(TableKind::Summary);
                        }
                    });

                    ui.separator();

                    if let Some(statement) = &self.statement.df {
                        let statement = statement.clone().lazy().filter(
                            col("Category")
                                .is_not_null()
                                .and(col("Parent Category").is_not_null()),
                        );
                        if let Some(budget) = &self.budget.df {
                            let budget = budget.clone().lazy();
                            let mut statement = statement.clone().lazy().with_columns([
                                col("Money In").cast(DataType::Float64).fill_null(0),
                                col("Money Out").cast(DataType::Float64).fill_null(0),
                                col("Fee").cast(DataType::Float64).fill_null(0),
                            ]);
                            statement = statement.group_by([col("Category")]).agg([
                                col("Money In").sum(),
                                col("Money Out").sum(),
                                col("Fee").sum(),
                            ]);

                            let mut result = budget.left_join(
                                statement.lazy(),
                                col("Category"),
                                col("Category"),
                            );
                            result = result.with_columns([
                                col("Budget Amount").cast(DataType::Float64).fill_null(0),
                                col("Money In").cast(DataType::Float64).fill_null(0),
                                col("Money Out").cast(DataType::Float64).fill_null(0),
                                col("Fee").cast(DataType::Float64).fill_null(0),
                            ]);
                            result = result.sort(["Category"], SortMultipleOptions::default());
                            result = result.with_column(
                                (col("Money In") + col("Money Out") + col("Fee")
                                    - col("Budget Amount"))
                                .alias("Balance"),
                            );

                            if let Some(previous_summary) = self.summary.df.clone() {
                                result = concat(
                                    [result, previous_summary.lazy()],
                                    UnionArgs::default(),
                                )?;
                                result = result
                                    .group_by(["Category"])
                                    .agg([col("Balance").sum()])
                                    .sort(["Category"], SortMultipleOptions::default());
                            } else {
                                log::info!("No previous summary");
                            }

                            let mut summary = result.clone().collect()?;

                            let totals = result
                                .select([col("*").exclude(["Category"]).sum()])
                                .with_column(lit("Total").alias("Category"))
                                .select([col("Category"), col("*").exclude(["Category"])])
                                .collect()?;
                            summary = summary.vstack(&totals)?;

                            self.summary = Table::new(summary);
                        } else {
                            ui.label("• Please import budget");
                        }
                    } else {
                        ui.label("• Please import statement");
                    }
                    return Ok(());
                }

                ui.display_table("summary", &mut self.summary, &self.settings.formatting)?;
                Ok(())
            })
        })
    }
}
