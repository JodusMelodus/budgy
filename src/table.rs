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
    lazy::{
        dsl::{Expr, col},
        frame::IntoLazy as _,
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
    pub fn from(mut self) -> Result<Self, BudgyError> {
        if let Some(df) = self.df {
            let mut cols = match self.kind {
                TableKind::Budget => vec!["Budget Amount"],
                TableKind::Statement => vec!["Money In", "Money Out", "Fee"],
                TableKind::Summary => {
                    vec!["Money In", "Money Out", "Fee", "Budget Amount", "Balance"]
                }
            };

            let columns = cols
                .iter_mut()
                .map(|c| col(*c).cast(DataType::Float64).fill_null(0.0))
                .collect::<Vec<Expr>>();

            self.df = Some(df.lazy().with_columns(columns).collect()?);
        }

        Ok(self)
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

            Self::from(Self {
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
