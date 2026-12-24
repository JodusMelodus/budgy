use crate::{
    app::Budgy,
    file::{FileIo, execute_async},
    table::Table,
    types::BudgyError,
};
use polars::{datatypes::DataType, df, frame::DataFrame, series::Series};

impl Budgy {
    pub fn generate_blank_budget(&mut self) -> Result<(), BudgyError> {
        let mut df = DataFrame::new(vec![
            Series::new_empty("Category".into(), &DataType::String).into(),
            Series::new_empty("Budget Amount".into(), &DataType::Float64).into(),
        ])?;

        let place_holder = {
            let category_column = self.statement.df.column("Category")?.unique()?;
            let chunked_array = category_column.str()?;
            let categories = chunked_array.into_iter().flatten().collect::<Vec<&str>>();
            let len = categories.len();

            df!(
                "Category" => categories,
                "Budget Amount" => vec![0.0f64; len]
            )?
        };
        df.extend(&place_holder)?;

        self.budget = Table::new(df.clone())?;
        self.budget.name = "budget.csv".to_owned();
        export_file(&self.tx, &self.budget)?;

        Ok(())
    }
}

pub fn export_file(tx: &std::sync::mpsc::Sender<FileIo>, table: &Table) -> Result<(), BudgyError> {
    let tx = tx.clone();
    let name = table.name.clone();
    let bytes = table.to_bytes()?;

    log::info!("Exporting file {name}...");

    execute_async(async move {
        if let Some(file) = rfd::AsyncFileDialog::new()
            .set_title(format!("Save {name}"))
            .set_file_name(&name)
            .add_filter("CSV Files", &["csv"])
            .save_file()
            .await
        {
            log::info!("Exported {name} successfully!");

            if let Err(e) = tx.send(FileIo::Export(file.write(&bytes).await)) {
                log::error!("Failed to send export confirmation: {e}");
            }
        }
    });

    Ok(())
}
