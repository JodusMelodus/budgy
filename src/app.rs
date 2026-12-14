use egui::{Theme, vec2};
use polars::{error::PolarsError, frame::DataFrame, lazy::frame::LazyFrame};
use rfd::{MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::mpsc::{Receiver, Sender, channel};
use thiserror::Error;

use crate::{
    app::shortcuts::CTRL_E,
    file::{BudgyFileType, ImportFile, import_budget, import_statement, import_summary},
    formatting::CurrencyFormatting,
    tabs::{Tabs, settings::Bank},
};

pub mod shortcuts {
    use egui::{Key, KeyboardShortcut, Modifiers};

    pub const CTRL_E: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::E);
    #[cfg(not(target_arch = "wasm32"))]
    pub const ALT_F4: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::F4);
}

#[derive(Debug, Error)]
pub enum BudgyError {
    #[error("Polars failed")]
    Polars(#[from] PolarsError),
    #[error("No DataFrame/LazyFrame")]
    MissingFrame(String),
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct Budget {
    pub categories: Vec<String>,
    pub amounts: Vec<f64>,
}

pub struct Budgy {
    pub summary: Option<DataFrame>,

    pub budget_df: Option<DataFrame>,
    pub budget_lf: Option<LazyFrame>,

    pub statement_df: Option<DataFrame>,
    pub statement_lf: Option<LazyFrame>,

    pub previous_summary_lf: Option<LazyFrame>,

    pub current_tab: Tabs,

    // File picking
    pub tx: Sender<ImportFile>,
    rx: Receiver<ImportFile>,

    pub budget: Budget,
    pub selected_bank: Bank,
    pub formatting: CurrencyFormatting,
    pub error: Option<String>,

    pub nav_collapsed: bool,
    pub theme: Theme,
    pub clear_cache: bool,
}

impl Budgy {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();

        let budget = if let Some(storage) = cc.storage {
            eframe::get_value::<Budget>(storage, "budget").unwrap_or_default()
        } else {
            Budget::default()
        };

        let selected_bank = if let Some(storage) = cc.storage {
            eframe::get_value::<Bank>(storage, "bank").unwrap_or_default()
        } else {
            Bank::default()
        };

        let formatting = if let Some(storage) = cc.storage {
            eframe::get_value::<CurrencyFormatting>(storage, "formatting").unwrap_or_default()
        } else {
            CurrencyFormatting::default()
        };

        Self {
            summary: None,

            budget_df: None,
            budget_lf: None,

            statement_df: None,
            statement_lf: None,

            previous_summary_lf: None,

            current_tab: Tabs::Statement,

            tx,
            rx,

            budget,
            selected_bank,
            formatting,
            error: None,

            nav_collapsed: false,
            theme: cc.egui_ctx.system_theme().unwrap_or(Theme::Dark),
            clear_cache: false,
        }
    }
}

impl eframe::App for Budgy {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.clear_cache {
            self.budget.categories = Vec::new();
            self.budget.amounts = Vec::new();
            self.budget_df = None;
            self.budget_lf = None;

            storage.remove_string(eframe::APP_KEY);
            storage.remove_string("budget");
            storage.remove_string("bank");
            storage.remove_string("formatting");
            storage.flush();
            self.clear_cache = false;
            log::info!("Cleared cache");
        } else if let Some(budget_df) = &self.budget_df {
            let category = budget_df
                .column("Category")
                .expect("Failed to get Category column")
                .str()
                .expect("Failed to convert to string")
                .into_iter()
                .map(|v| v.unwrap_or_default().to_owned())
                .collect::<Vec<String>>();
            let budget_amount = budget_df
                .column("Budget Amount")
                .expect("Failed to get Category column")
                .f64()
                .expect("Failed to convert to float")
                .into_iter()
                .map(|v| v.unwrap_or_default())
                .collect::<Vec<f64>>();

            self.budget.categories = category;
            self.budget.amounts = budget_amount;

            eframe::set_value(storage, "budget", &self.budget);
            log::info!("Saved successfully!");
        }
        eframe::set_value(storage, "bank", &self.selected_bank);
        eframe::set_value(storage, "formatting", &self.formatting);
    }

    fn auto_save_interval(&self) -> core::time::Duration {
        core::time::Duration::from_secs(1)
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        ui.ctx().set_theme(self.theme);

        if ui.ctx().input_mut(|i| i.consume_shortcut(&CTRL_E)) {
            self.export_csv()
                .map_err(|e| self.error = Some(e.to_string()))
                .ok();
        }

        while let Ok(file) = self.rx.try_recv() {
            match file.file_type {
                BudgyFileType::Budget => {
                    self.budget_df = None;
                    self.budget_lf = import_budget(file.bytes)
                        .map_err(|e| self.error = Some(e.to_string()))
                        .ok();
                    self.budget.categories = Vec::new();
                    self.budget.amounts = Vec::new();
                }
                BudgyFileType::Statement => {
                    self.statement_df = None;
                    self.statement_lf = import_statement(file.bytes)
                        .map_err(|e| self.error = Some(e.to_string()))
                        .ok();
                }
                BudgyFileType::Summary => {
                    self.previous_summary_lf = import_summary(file.bytes)
                        .map_err(|e: crate::file::BudgyFileError| self.error = Some(e.to_string()))
                        .ok();
                }
            }
        }

        self.menu(ui);

        self.navigation(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().button_padding = vec2(8.0, 4.0);

            if let Err(e) = match self.current_tab {
                Tabs::Statement => self.display_statement_tab(ui),
                Tabs::Summary => self.display_summary_tab(ui),
                Tabs::Budget => self.display_budget_tab(ui),
                Tabs::Settings => self.display_settings(ui, frame),
            } {
                match e {
                    BudgyError::Polars(e) => self.error = Some(format!("Polars Error: {e}")),
                    BudgyError::MissingFrame(e) => self.error = Some(format!("Missing Frame: {e}")),
                }
            }
        });

        if let Some(error) = self.error.clone()
            && rfd::MessageDialog::new()
                .set_title("Error")
                .set_description(&error)
                .set_buttons(MessageButtons::Ok)
                .set_level(MessageLevel::Error)
                .show()
                == MessageDialogResult::Ok
        {
            self.error = None;
            log::error!("{error}");
        }
    }
}
