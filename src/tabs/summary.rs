use egui::{Align, Layout, vec2};
use polars::{
    datatypes::DataType,
    lazy::{
        dsl::{col, dtype_col, lit},
        frame::IntoLazy as _,
    },
    prelude::{JoinArgs, JoinCoalesce, JoinType, Literal as _},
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
                    let Some(statement) = self.statement.df.clone() else {
                        ui.label("• Please import statement");
                        return Ok(());
                    };
                    let statement = statement
                        .lazy()
                        .select([
                            col("Category"),
                            col("Money In"),
                            col("Money Out"),
                            col("Fee"),
                        ])
                        .group_by([col("Category")])
                        .agg([
                            col("Money In").sum(),
                            col("Money Out").sum(),
                            col("Fee").sum(),
                        ]);

                    let Some(budget) = self.budget.df.clone() else {
                        ui.label("• Please import budget");
                        return Ok(());
                    };
                    let budget = budget.lazy();

                    let mut summary = budget.left_join(statement, col("Category"), col("Category"));

                    // Actual balance calculation
                    summary = summary.with_column(
                        (col("Money In") + col("Money Out") + col("Fee")).alias("Net"),
                    );

                    // If there is a summary already treat it as the previous summary and add the Category
                    // and Balance via join
                    let previous_summary = if let Some(previous_summary) = self.summary.df.clone() {
                        let previous_summary = previous_summary
                            .lazy()
                            .select([col("Category"), col("Balance").alias("Previous Balance")]);
                        summary = summary.join(
                            previous_summary,
                            [col("Category")],
                            [col("Category")],
                            JoinArgs::new(JoinType::Full)
                                .with_coalesce(JoinCoalesce::CoalesceColumns),
                        );

                        // Edit and replace nulls
                        summary = summary
                            .with_columns([dtype_col(&DataType::Float64).fill_null(0.0.lit())]);
                        true
                    } else {
                        false
                    };

                    summary = summary.with_columns([
                        (col("Net")
                            + if previous_summary {
                                col("Previous Balance")
                            } else {
                                0.0.lit()
                            })
                        .alias("Balance"),
                        (col("Net")
                            + if previous_summary {
                                col("Previous Balance")
                            } else {
                                0.0.lit()
                            }
                            - col("Budget Amount"))
                        .alias("Budget Balance"),
                    ]);

                    // Calculate totals for columns
                    let totals = summary
                        .clone()
                        .select([col("*").exclude(["Category"]).sum()])
                        .with_column(lit("Total").alias("Category"))
                        .select([
                            col("Category"),
                            col("Budget Amount"),
                            col("*").exclude(["Category", "Budget Amount"]),
                        ])
                        .collect()?;

                    let result = summary.collect()?.vstack(&totals)?;

                    self.summary = Table::from(Table {
                        df: Some(result),
                        ..Default::default()
                    })?;
                }

                ui.display_table("summary", &mut self.summary, &self.settings.formatting)?;
                Ok(())
            })
        })
    }
}
