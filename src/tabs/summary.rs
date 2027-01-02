use crate::{
    app::Budgy,
    file::export_file,
    message_dialog::{
        MessageDialog as _, MessageDialogButtons, MessageDialogKind, MessageDialogResponse,
    },
    table::{Table, TableView},
    tabs::column_filter,
    types::BudgyError,
    ui::{ButtonExt as _, UiExt as _},
};
use polars::{
    datatypes::DataType,
    frame::DataFrame,
    lazy::{
        dsl::{col, dtype_col, lit},
        frame::{IntoLazy as _, LazyFrame},
    },
    prelude::{JoinArgs, JoinCoalesce, JoinType, Literal as _},
};

impl Budgy {
    pub fn display_summary_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.caption("Summary");
            self.summary_options(ui)?;

            if self.show_summary_help
                && matches!(
                    ui.message_dialog(
                        "Summary Help",
                        |ui| {
                            ui.label("• If you have a previous summary import it");
                        },
                        MessageDialogKind::Info,
                        MessageDialogButtons::Ok,
                    ),
                    Some(MessageDialogResponse::Ok)
                )
            {
                self.show_summary_help = false;
            }

            TableView::new(&mut self.summary, &self.settings.formatting, "summary")
                .show(ui, &self.edit_mode)
        })
    }

    fn summary_options(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.table_options(|ui| {
            if ui.icon_button("📥", "Import").clicked() {
                self.import_file();
            }
            if ui.icon_button("📤", "Export").clicked() {
                if self.summary.name.is_empty() {
                    self.summary.name = "summary.csv".to_owned();
                }

                export_file(&self.tx, &self.summary)?;
            }
            ui.separator();
            if ui.icon_button("📊", "Generate").clicked() {
                let statement = self
                    .statement
                    .df
                    .clone()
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

                let budget = self.budget.df.clone().lazy();
                let mut summary = budget
                    .left_join(statement, col("Category"), col("Category"))
                    .with_column((col("Money In") + col("Money Out") + col("Fee")).alias("Net"));

                let previous_summary = self.add_previous_summary(&mut summary);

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

                self.summary = Table::new(add_total_row(summary)?)?;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                if ui.icon_button("❔", "Help").clicked() {
                    self.show_summary_help = true;
                }
                ui.separator();
                column_filter(ui, &mut self.summary);
            });
            Ok(())
        })
    }

    fn add_previous_summary(&self, summary: &mut LazyFrame) -> bool {
        // If there is a summary already treat it as the previous summary and add the Category
        // and Balance via join
        if self.summary.df.is_empty() {
            false
        } else {
            let previous_summary = self
                .summary
                .df
                .clone()
                .lazy()
                .select([col("Category"), col("Balance").alias("Previous Balance")]);
            *summary = summary.clone().join(
                previous_summary,
                [col("Category")],
                [col("Category")],
                JoinArgs::new(JoinType::Full).with_coalesce(JoinCoalesce::CoalesceColumns),
            );

            // Edit and replace nulls
            *summary = summary
                .clone()
                .with_columns([dtype_col(&DataType::Float64).fill_null(0.0.lit())]);
            true
        }
    }
}

fn add_total_row(df: LazyFrame) -> Result<DataFrame, BudgyError> {
    // Calculate totals for columns
    let totals = df
        .clone()
        .select([col("*").exclude(["Category"]).sum()])
        .with_column(lit("Total").alias("Category"))
        .select([
            col("Category"),
            col("Budget Amount"),
            col("*").exclude(["Category", "Budget Amount"]),
        ])
        .collect()?;

    Ok(df.collect()?.vstack(&totals)?)
}
