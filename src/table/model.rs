use crate::types::BudgyError;
use indexmap::IndexMap;
use polars::{
    datatypes::DataType,
    frame::{DataFrame, column::Column},
    io::{
        SerReader as _, SerWriter as _,
        csv::{
            read::{CsvParseOptions, CsvReadOptions},
            write::CsvWriter,
        },
    },
    lazy::{dsl::dtype_col, frame::IntoLazy as _},
};
use std::{collections::HashMap, io::Cursor};

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum TableKind {
    #[default]
    Budget,
    Statement,
    Summary,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Table {
    pub df: DataFrame,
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
            df: df
                .lazy()
                .with_columns([dtype_col(&DataType::Float64).fill_null(0.0)])
                .collect()?,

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
        let mut bytes = Vec::new();
        let mut df = self.df.clone();

        CsvWriter::new(&mut bytes)
            .include_header(true)
            .with_separator(b',')
            .finish(&mut df)?;

        Ok(bytes)
    }

    pub fn apply_edit(&mut self, row: usize, col: usize, text: &str) -> Result<(), BudgyError> {
        let column = &self.df.get_columns()[col];
        let new = match column.dtype() {
            DataType::Float64 => {
                let mut v: Vec<Option<f64>> = column.f64()?.iter().collect();
                v[row] = text.trim().parse().ok();
                Column::new(column.name().clone(), v)
            }
            DataType::String => {
                let mut v: Vec<Option<String>> =
                    column.str()?.iter().map(|s| s.map(str::to_owned)).collect();
                v[row] = Some(text.to_owned());
                Column::new(column.name().clone(), v)
            }
            _ => return Ok(()),
        };
        self.df.replace_column(col, new)?;

        Ok(())
    }
}
