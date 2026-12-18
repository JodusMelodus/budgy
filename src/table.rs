use std::{collections::HashMap, io::Cursor};

use indexmap::IndexMap;
use polars::{
    frame::DataFrame,
    io::{
        SerReader as _, SerWriter as _,
        csv::{
            read::{CsvParseOptions, CsvReadOptions},
            write::CsvWriter,
        },
    },
};
use rfd::FileHandle;

use crate::{
    file::{ImportFile, execute_async},
    types::BudgyError,
};

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TableState {
    pub df: Option<DataFrame>,
    pub file_name: String,

    pub edit_mode: bool,
    pub edits: HashMap<(usize, usize), String>,

    pub sorting: IndexMap<String, bool>,
    pub filter: IndexMap<String, String>,
}

impl TableState {
    pub fn new(df: DataFrame) -> Self {
        Self {
            df: Some(df),
            ..Default::default()
        }
    }

    pub fn from_file(file: ImportFile) -> Result<Self, BudgyError> {
        if file.bytes.is_empty() {
            Err(BudgyError::EmptyFile)
        } else {
            let df = Some(
                CsvReadOptions::default()
                    .with_has_header(true)
                    .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
                    .into_reader_with_file_handle(Cursor::new(file.bytes))
                    .finish()?,
            );

            Ok(Self {
                df,
                file_name: file.name,
                ..Default::default()
            })
        }
    }

    async fn export_csv(self, file: &FileHandle) -> Result<(), BudgyError> {
        let Some(mut df) = self.df else {
            return Err(BudgyError::NoDataFrame(self.file_name));
        };

        let mut buffer = Vec::new();

        CsvWriter::new(Cursor::new(&mut buffer))
            .include_header(true)
            .with_separator(b',')
            .finish(&mut df)?;

        Ok(file.write(&buffer).await?)
    }

    pub fn save_file(self) {
        execute_async(async move {
            if let Some(file) = rfd::AsyncFileDialog::new()
                .set_title(format!("Save {}", self.file_name))
                .set_file_name(format!("{}.csv", self.file_name))
                .add_filter("CSV Files", &["csv"])
                .save_file()
                .await
            {
                self.export_csv(&file).await.expect("Failed to export file");
            }
        });
    }
}
