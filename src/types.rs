use std::collections::HashMap;

use polars::{error::PolarsError, frame::DataFrame};

use crate::{
    app::Budgy,
    file::{BudgyFileError, BudgyFileType, ImportFile, import_csv_file},
};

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
    #[error("No DataFrame/LazyFrame")]
    MissingFrame(String),
    #[error("File error")]
    FileError(#[from] BudgyFileError),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct TableState {
    pub df: Option<DataFrame>,

    pub edit_mode: bool,
    pub edits: HashMap<(usize, usize), String>,

    pub order_by: Option<String>,
    pub filter: Vec<String>,
}

impl TableState {
    pub fn load_from_file(app: &mut Budgy, file: ImportFile) -> Result<(), BudgyError> {
        match file.file_type {
            BudgyFileType::Budget => {
                app.budget = Self {
                    df: Some(import_csv_file(file.bytes)?),
                    ..Default::default()
                };
            }
            BudgyFileType::Statement => {
                app.statement = Self {
                    df: Some(import_csv_file(file.bytes)?),
                    ..Default::default()
                };
            }
            BudgyFileType::Summary => {
                app.summary = Self {
                    df: Some(import_csv_file(file.bytes)?),
                    ..Default::default()
                };
            }
        }
        Ok(())
    }
}
