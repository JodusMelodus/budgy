use std::io::Cursor;

use polars::{
    datatypes::DataType,
    df,
    error::PolarsError,
    frame::DataFrame,
    io::{
        SerReader as _, SerWriter as _,
        csv::{
            read::{CsvParseOptions, CsvReadOptions},
            write::CsvWriter,
        },
    },
    lazy::{
        dsl::col,
        frame::{IntoLazy as _, LazyFrame},
    },
    series::Series,
};
use rfd::FileHandle;
use thiserror::Error;

use crate::app::{Budgy, BudgyError};

pub enum BudgyFileType {
    Budget,
    Statement,
    Summary,
}

pub struct ImportFile {
    pub file_type: BudgyFileType,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Error)]
pub enum BudgyFileError {
    #[error("Budget file is empty")]
    Empty,
    #[error("Failed to read CSV data")]
    Polars(#[from] PolarsError),
    #[error("Failed to write file")]
    File(#[from] std::io::Error),
}

#[cfg(target_arch = "wasm32")]
pub fn execute<F: std::future::Future<Output = ()> + 'static>(f: F) {
    wasm_bindgen_futures::spawn_local(f);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn execute<F: std::future::Future<Output = ()> + Send + 'static>(f: F) {
    std::thread::spawn(move || pollster::block_on(f));
}

fn import_csv_file(bytes: Vec<u8>) -> Result<LazyFrame, BudgyFileError> {
    if bytes.is_empty() {
        return Err(BudgyFileError::Empty);
    }

    Ok(CsvReadOptions::default()
        .with_has_header(true)
        .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
        .into_reader_with_file_handle(Cursor::new(bytes))
        .finish()?
        .lazy())
}

pub fn import_statement(bytes: Vec<u8>) -> Result<LazyFrame, BudgyFileError> {
    let mut lazy_frame = import_csv_file(bytes)?;

    lazy_frame = lazy_frame.filter(
        col("Category")
            .is_not_null()
            .and(col("Parent Category").is_not_null()),
    );

    Ok(lazy_frame)
}

pub fn import_budget(bytes: Vec<u8>) -> Result<LazyFrame, BudgyFileError> {
    import_csv_file(bytes)
}

pub fn import_summary(bytes: Vec<u8>) -> Result<LazyFrame, BudgyFileError> {
    import_csv_file(bytes)
}

pub async fn export_csv(
    file: &FileHandle,
    data_frame: &mut DataFrame,
) -> Result<(), BudgyFileError> {
    let mut buffer = Vec::new();

    CsvWriter::new(Cursor::new(&mut buffer))
        .include_header(true)
        .with_separator(b',')
        .finish(data_frame)?;

    file.write(&buffer).await?;
    Ok(())
}

impl Budgy {
    pub fn open_csv_file(&self, file_type: BudgyFileType) {
        let tx = self.tx.clone();

        execute(async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("CSV Files", &["csv"])
                .pick_file()
                .await
            else {
                log::error!("Failed to read CSV file");
                return;
            };

            let bytes = file.read().await;
            if let Err(e) = tx.send(ImportFile { file_type, bytes }) {
                log::error!("Failed to send loaded file data: {e}");
            }
        });
    }

    pub fn export_csv(&self) -> Result<(), BudgyError> {
        let Some(budget_summary_df) = self.summary.clone() else {
            Err(BudgyError::MissingFrame("Summary".to_owned()))?
        };

        let summary = budget_summary_df
            .lazy()
            .select([col("Category"), col("Balance")])
            .collect()?;

        save_file("Summary", summary);

        Ok(())
    }

    pub fn generate_blank_budget(&mut self) -> Result<(), BudgyError> {
        let df = if let Some(df) = self.budget_df.clone() {
            df
        } else {
            let mut df = DataFrame::new(vec![
                Series::new_empty("Category".into(), &DataType::String).into(),
                Series::new_empty("Budget Amount".into(), &DataType::Float64).into(),
            ])?;

            let place_holder = if let Some(statement) = &self.statement_df {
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

            self.budget_df = Some(df.clone());
            self.budget_lf = Some(df.clone().lazy());
            df
        };

        save_file("Budget", df);

        Ok(())
    }
}

fn save_file(file_name: &'static str, mut df: DataFrame) {
    execute(async move {
        if let Some(file) = rfd::AsyncFileDialog::new()
            .set_title(format!("Save {file_name}"))
            .set_file_name(format!("{}.csv", file_name.to_lowercase()))
            .add_filter("CSV Files", &["csv"])
            .save_file()
            .await
        {
            export_csv(&file, &mut df)
                .await
                .expect("Failed to save file");
        }
    });
}
