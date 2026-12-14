use egui::Theme;

use crate::{formatting::CurrencyFormatting, tabs::Tabs, types::BankingAgency};

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct Budget {
    pub categories: Vec<String>,
    pub amounts: Vec<f64>,
}

#[derive(serde::Serialize, serde::Deserialize, smart_default::SmartDefault)]
pub struct Settings {
    pub budget: Budget,
    pub banking_agency: BankingAgency,
    pub current_tab: Tabs,
    pub formatting: CurrencyFormatting,
    #[default(Theme::Dark)]
    pub theme: Theme,
    pub navigation_collapsed: bool,
}
