use crate::{
    app::{Budgy, BudgyError},
    extra_ui::{DataFrameUi as _, Title as _},
    file::BudgyFileType,
};

impl Budgy {
    pub fn display_statement_tab(&mut self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.title("Statement");
        ui.separator();

        if let Some(df) = &self.statement_df {
            ui.display_dataframe(df);
        } else if let Some(lf) = self.statement_lf.clone() {
            self.statement_df = Some(lf.collect()?);
        } else if ui.button("Import Statement").clicked() {
            self.open_csv_file(BudgyFileType::Statement);
        }

        Ok(())
    }
}
