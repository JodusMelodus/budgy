use polars::{
    frame::DataFrame, lazy::frame::IntoLazy as _, prelude::NamedFrom as _, series::Series,
};

use crate::{
    app::Budgy,
    extra_ui::{ResponseExt as _, UiExt as _},
    types::BudgyError,
};

impl Budgy {
    pub fn display_budget_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.tab(1.1, |ui| {
            ui.title("Budget");
            ui.separator();

            if let Some(df) = &self.budget_df {
                ui.display_dataframe("budget", df, &self.settings.formatting);
            } else if let Some(lf) = self.budget_lf.clone() {
                self.budget_df = Some(lf.collect()?);
            } else if !self.settings.budget.categories.is_empty() {
                let df = DataFrame::new(vec![
                    Series::new("Category".into(), self.settings.budget.categories.clone()).into(),
                    Series::new("Budget Amount".into(), self.settings.budget.amounts.clone())
                        .into(),
                ])?;
                self.budget_df = Some(df.clone());
                self.budget_lf = Some(df.lazy());
            } else if ui.button("Generate Blank Budget").point().clicked() {
                self.generate_blank_budget()?;
            }
            Ok(())
        })
    }
}
