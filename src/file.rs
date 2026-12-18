use polars::{datatypes::DataType, df, frame::DataFrame, series::Series};

use crate::{app::Budgy, table::TableState, types::BudgyError};

pub enum BudgyFileType {
    Budget,
    Statement,
    Summary,
}

pub struct ImportFile {
    pub name: String,
    pub file_type: BudgyFileType,
    pub bytes: Vec<u8>,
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
    pub fn open_csv_file(&self, file_type: BudgyFileType) {
        let tx = self.tx.clone();

        execute_async(async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("CSV Files", &["csv"])
                .pick_file()
                .await
            else {
                log::error!("Failed to read CSV file");
                return;
            };

            let bytes = file.read().await;
            let name = file.file_name();
            if let Err(e) = tx.send(ImportFile {
                name,
                file_type,
                bytes,
            }) {
                log::error!("Failed to send loaded file data: {e}");
            }
        });
    }

    pub fn generate_blank_budget(&mut self) -> Result<(), BudgyError> {
        let mut df = DataFrame::new(vec![
            Series::new_empty("Category".into(), &DataType::String).into(),
            Series::new_empty("Budget Amount".into(), &DataType::Float64).into(),
        ])?;

        let place_holder = if let Some(statement) = &self.statement.df {
            let chunked_array = statement.column("Category")?.unique()?.str()?.drop_nulls();
            let categories = chunked_array.into_no_null_iter().collect::<Vec<&str>>();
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

        self.budget = TableState::new(df.clone());
        self.budget.clone().save_file();

        Ok(())
    }
}
