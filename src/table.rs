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

use crate::types::BudgyError;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum TableKind {
    #[default]
    Budget,
    Statement,
    Summary,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Table {
    pub df: Option<DataFrame>,
    pub name: String,
    pub kind: TableKind,

    pub edit_mode: bool,
    pub edits: HashMap<(usize, usize), String>,

    pub sorting: IndexMap<String, bool>,
    pub filter: IndexMap<String, String>,
}

impl Table {
    pub fn new(df: DataFrame) -> Self {
        Self {
            df: Some(df),
            ..Default::default()
        }
    }

    pub fn from_import_file(
        name: String,
        kind: TableKind,
        bytes: Vec<u8>,
    ) -> Result<Self, BudgyError> {
        if bytes.is_empty() {
            Err(BudgyError::EmptyFile)
        } else {
            let df = Some(
                CsvReadOptions::default()
                    .with_has_header(true)
                    .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
                    .into_reader_with_file_handle(Cursor::new(bytes))
                    .finish()?,
            );

            Ok(Self {
                df,
                name,
                kind,
                ..Default::default()
            })
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, BudgyError> {
        let Some(mut df) = self.df.clone() else {
            return Err(BudgyError::NoDataFrame(self.name.clone()));
        };

        let mut bytes = Vec::new();

        CsvWriter::new(&mut bytes)
            .include_header(true)
            .with_separator(b',')
            .finish(&mut df)?;

        Ok(bytes)
    }
}
