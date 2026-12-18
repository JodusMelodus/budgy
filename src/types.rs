use std::collections::HashMap;

use indexmap::IndexMap;
use polars::{error::PolarsError, frame::DataFrame};

use crate::file::{ImportFile, import_csv_file};

#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Clone,
    Copy,
    derive_more::Debug,
    strum::EnumIter,
    Default,
)]
pub enum BankingAgency {
    #[debug("ABSA")]
    Absa,
    #[debug("Discovery Bank")]
    Discovery,
    #[default]
    #[debug("Capitec")]
    Capitec,
    #[debug("FNB")]
    Fnb,
    #[debug("GoTyme Bank")]
    GoTyme,
    #[debug("Investec")]
    Investec,
    #[debug("Nedbank")]
    Nedbank,
    #[debug("Standard Bank")]
    Standard,
}

#[derive(Debug, thiserror::Error)]
pub enum BudgyError {
    #[error("Polars failed")]
    Polars(#[from] PolarsError),
    #[error("Empty File")]
    EmptyFile,
    #[error("File Error")]
    File(#[from] std::io::Error),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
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
        Ok(Self {
            df: Some(import_csv_file(file.bytes)?),
            file_name: file.name,
            ..Default::default()
        })
    }
}
