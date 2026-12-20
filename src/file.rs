use polars::{datatypes::DataType, df, frame::DataFrame, series::Series};

use crate::{
    app::Budgy,
    table::{Table, TableKind},
    types::BudgyError,
};

#[expect(clippy::large_enum_variant)]
pub enum FileIo {
    Import(Result<Table, BudgyError>),
    Export(Result<(), std::io::Error>),
}

#[cfg(target_arch = "wasm32")]
pub fn execute_async<F: std::future::Future<Output = ()> + 'static>(f: F) {
    wasm_bindgen_futures::spawn_local(f);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn execute_async<F: std::future::Future<Output = ()> + Send + 'static>(f: F) {
    std::thread::spawn(move || pollster::block_on(f));
}

impl Budgy {
    pub fn import_file(&self, table_kind: TableKind) {
        let tx = self.tx.clone();

        log::info!("Importing file...");

        execute_async(async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("CSV Files", &["csv"])
                .pick_file()
                .await
            else {
                return;
            };

            log::info!("Imported {} successfully!", file.file_name());

            if let Err(e) = tx.send(FileIo::Import(Table::from_import_file(
                file.file_name(),
                table_kind,
                file.read().await,
            ))) {
                log::error!("Failed to send imported file: {e}");
            }
        });
    }

    pub fn export_file(&self, table: &Table) {
        let tx = self.tx.clone();
        let name = table.name.clone();
        let Ok(bytes) = table.to_bytes() else {
            return;
        };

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
    }

    pub fn generate_blank_budget(&mut self) -> Result<(), BudgyError> {
        let mut df = DataFrame::new(vec![
            Series::new_empty("Category".into(), &DataType::String).into(),
            Series::new_empty("Budget Amount".into(), &DataType::Float64).into(),
        ])?;

        let place_holder = if let Some(statement) = &self.statement.df {
            let category_column = statement.column("Category")?.unique()?;
            let chunked_array = category_column.str()?;
            let categories = chunked_array.into_iter().flatten().collect::<Vec<&str>>();
            let len = categories.len();

            df!(
                "Category" => categories,
                "Budget Amount" => vec![0.0f64; len]
            )?
        } else {
            df!(
                "Category" => ["Test"],
                "Budget Amount" => [0.0f64]
            )?
        };
        df.extend(&place_holder)?;

        self.budget = Table::from(Table {
            df: Some(df.clone()),
            ..Default::default()
        })?;
        self.budget.name = "budget.csv".to_owned();
        self.export_file(&self.budget);

        Ok(())
    }
}
