use egui::Theme;
use polars::error::PolarsError;

use crate::{formatting::CurrencyFormatting, tabs::Tabs};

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
    #[error("Polars failed: {0}")]
    Polars(#[from] PolarsError),
    #[error("Empty File")]
    EmptyFile,
    #[error("File Error: {0}")]
    File(#[from] std::io::Error),
    #[error("Unknown file: {0}")]
    UnknownFile(String),
}

#[derive(serde::Serialize, serde::Deserialize, smart_default::SmartDefault)]
pub struct Settings {
    pub banking_agency: BankingAgency,
    pub current_tab: Tabs,
    pub formatting: CurrencyFormatting,
    #[default(Theme::Dark)]
    pub theme: Theme,
    pub navigation_collapsed: bool,
}
