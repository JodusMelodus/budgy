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
use std::io::Cursor;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq)]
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

    pub sorting: IndexMap<String, bool>,
    pub filter: IndexMap<String, String>,
    pub column_filter: Vec<String>,
}

impl Table {
    pub fn new(df: DataFrame) -> Result<Self, BudgyError> {
        let column_filter = df
            .get_column_names()
            .iter()
            .map(|v| v.to_string())
            .collect();

        Ok(Self {
            df: df
                .lazy()
                .with_columns([dtype_col(&DataType::Float64).fill_null(0.0)])
                .collect()?,
            column_filter,
            ..Default::default()
        })
    }

    pub fn from_import_file(name: String, bytes: Vec<u8>) -> Result<Self, BudgyError> {
        if bytes.is_empty() {
            Err(BudgyError::EmptyFile)?;
        }

        let df = CsvReadOptions::default()
            .with_has_header(true)
            .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
            .into_reader_with_file_handle(Cursor::new(bytes))
            .finish()?;

        let column_names = df
            .get_column_names()
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<String>>();

        let mut table = Self::new(df)?;

        table.kind = if column_names.contains(&"Category".to_owned())
            && column_names.contains(&"Budget Amount".to_owned())
            && column_names.len() == 2
        {
            TableKind::Budget
        } else if column_names.contains(&"Account".to_owned())
            && column_names.contains(&"Description".to_owned())
        {
            TableKind::Statement
        } else if column_names.contains(&"Budget Amount".to_owned())
            && column_names.contains(&"Balance".to_owned())
        {
            TableKind::Summary
        } else {
            Err(BudgyError::UnknownFile(name.clone()))?
        };

        table.name = name;
        Ok(table)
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
