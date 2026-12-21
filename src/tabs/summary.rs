use egui::{Align, Layout, vec2};
use polars::{
    chunked_array::ops::SortMultipleOptions,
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
                ui.spacing_mut().item_spacing = vec2(5.0, 10.0);

                ui.horizontal(|ui| {
                    ui.label("• If you have a previous summary import it here:");
                    if ui.button("Load previous summary").point().clicked() {
                        self.import_file(TableKind::Summary);
                    }
                });

                ui.separator();
                if ui.button("Generate").point().clicked() {
                    if let Some(statement) = &self.statement.df {
                        let mut statement = statement.clone().lazy().filter(
                            col("Category")
                                .is_not_null()
                                .and(col("Parent Category").is_not_null()),
                        );
                        if let Some(budget) = &self.budget.df {
                            let budget = budget.clone().lazy();
                            statement = statement
                                .group_by([col("Category")])
                                .agg([
                                    col("Money In").sum(),
                                    col("Money Out").sum(),
                                    col("Fee").sum(),
                                ])
                                .filter(col("Category").neq(lit("Total")));

                            let mut result = budget.left_join(
                                statement.lazy(),
                                col("Category"),
                                col("Category"),
                            );
                            result = result
                                .sort(["Category"], SortMultipleOptions::default())
                                .with_column(
                                    (col("Money In") + col("Money Out") + col("Fee")
                                        - col("Budget Amount"))
                                    .alias("Balance"),
                                );

                            if let Some(mut previous_summary) = self.summary.df.clone() {
                                previous_summary = previous_summary
                                    .lazy()
                                    .filter(col("Category").neq(lit("Total")))
                                    .collect()?;
                                result = concat(
                                    [result, previous_summary.lazy()],
                                    UnionArgs::default(),
                                )?;
                            } else {
                                log::info!("No previous summary");
                            }

                            let mut summary = result.clone().collect()?;

                            let totals = result
                                .select([col("*").exclude(["Category"]).sum()])
                                .with_column(lit("Total").alias("Category"))
                                .select([
                                    col("Category"),
                                    col("Budget Amount"),
                                    col("*").exclude(["Category", "Budget Amount"]),
                                ])
                                .collect()?;

                            summary = summary
                                .vstack(&totals)?
                                .lazy()
                                .group_by(["Category"])
                                .agg([
                                    col("Budget Amount").sum(),
                                    col("Money In").sum(),
                                    col("Money Out").sum(),
                                    col("Fee").sum(),
                                    col("Balance").sum(),
                                ])
                                .collect()?;

                            self.summary = Table::from(Table {
                                df: Some(summary),
                                ..Default::default()
                            })?;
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
