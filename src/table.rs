use std::{collections::HashMap, io::Cursor};

use indexmap::IndexMap;
use polars::{
    datatypes::DataType,
    frame::DataFrame,
    io::{
        SerReader as _, SerWriter as _,
        csv::{
            read::{CsvParseOptions, CsvReadOptions},
            write::CsvWriter,
        },
    },
    lazy::{dsl::dtype_col, frame::IntoLazy as _},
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
    pub fn new(df: DataFrame) -> Result<Self, BudgyError> {
        Ok(Self {
            df: Some(
                df.lazy()
                    .with_columns([dtype_col(&DataType::Float64).fill_null(0.0)])
                    .collect()?,
            ),
            ..Default::default()
        })
    }

    pub fn from_import_file(
        name: String,
        kind: TableKind,
        bytes: Vec<u8>,
    ) -> Result<Self, BudgyError> {
        if bytes.is_empty() {
            Err(BudgyError::EmptyFile)
        } else {
            let df = CsvReadOptions::default()
                .with_has_header(true)
                .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
                .into_reader_with_file_handle(Cursor::new(bytes))
                .finish()?;

            let mut table = Self::new(df)?;
            table.name = name;
            table.kind = kind;
            Ok(table)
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
