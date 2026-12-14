use polars::{
    chunked_array::ops::SortMultipleOptions,
    datatypes::DataType,
    lazy::dsl::{col, concat, lit},
    prelude::UnionArgs,
};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    file::BudgyFileType,
    types::BudgyError,
};

impl Budgy {
    pub fn display_summary_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.title("Summary");
            ui.separator();

            let Some(df) = &self.summary else {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 10.0);

                ui.horizontal(|ui| {
                    ui.label("• If you have a previous summary import it here:");
                    if ui.button("Load previous summary").point().clicked() {
                        self.open_csv_file(BudgyFileType::Summary);
                    }
                });

                ui.separator();

                if let Some(mut statement) = self.statement_lf.clone() {
                    if let Some(budget) = self.budget_lf.clone() {
                        statement = statement.with_columns([
                            col("Money In").cast(DataType::Float64).fill_null(0),
                            col("Money Out").cast(DataType::Float64).fill_null(0),
                            col("Fee").cast(DataType::Float64).fill_null(0),
                        ]);

                        statement = statement.group_by([col("Category")]).agg([
                            col("Money In").sum(),
                            col("Money Out").sum(),
                            col("Fee").sum(),
                        ]);

                        let mut result =
                            statement.left_join(budget, col("Category"), col("Category"));
                        result = result
                            .with_column(col("Budget Amount").cast(DataType::Float64).fill_null(0));
                        result = result.sort(["Category"], SortMultipleOptions::default());

                        result = result.with_column(
                            (col("Money In") + col("Money Out") + col("Fee")
                                - col("Budget Amount"))
                            .alias("Balance"),
                        );

                        if let Some(previous_summary) = self.previous_summary_lf.clone() {
                            result = concat([result, previous_summary], UnionArgs::default())?;
                            result = result
                                .group_by(["Category"])
                                .agg([col("Balance").sum()])
                                .sort(["Category"], SortMultipleOptions::default());
                        } else {
                            log::info!("No previous summary");
                        }

                        let mut summary = result.clone().collect()?;
                        let totals = result
                            .drop(["Category"])
                            .select([col("*").sum()])
                            .with_column(lit("Total").alias("Category"))
                            .select([col("Category"), col("*").exclude(["Category"])])
                            .collect()?;
                        summary = summary.vstack(&totals)?;

                        self.summary = Some(summary);
                    } else {
                        ui.label("• Please import budget");
                    }
                } else {
                    ui.label("• Please import statement");
                }
                return Ok(());
            };

            ui.display_dataframe("summary", df, &self.settings.formatting);
            Ok(())
        })
    }
}
