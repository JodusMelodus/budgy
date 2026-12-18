use rfd::{MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::{file::FileIo, settings::Settings, table::Table, tabs::Tabs, types::BudgyError};

pub struct Budgy {
    pub statement: Table,
    pub budget: Table,
    pub summary: Table,
    // File picking
    pub tx: Sender<FileIo>,
    rx: Receiver<FileIo>,
    pub error: Option<String>,
    pub clear_cache: bool,
    pub settings: Settings,
}

impl Budgy {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();

        let (statement, budget, summary, settings) = if let Some(storage) = cc.storage {
            (
                eframe::get_value::<Table>(storage, "statement").unwrap_or_default(),
                eframe::get_value::<Table>(storage, "budget").unwrap_or_default(),
                eframe::get_value::<Table>(storage, "summary").unwrap_or_default(),
                eframe::get_value::<Settings>(storage, "settings").unwrap_or_default(),
            )
        } else {
            (
                Table::default(),
                Table::default(),
                Table::default(),
                Settings::default(),
            )
        };

        Self {
            statement,
            budget,
            summary,

            tx,
            rx,
            error: None,
            clear_cache: false,
            settings,
        }
    }
}

impl eframe::App for Budgy {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.clear_cache {
            self.statement = Table::default();
            self.budget = Table::default();
            self.summary = Table::default();

            storage.remove_string("statement");
            storage.remove_string("budget");
            storage.remove_string("summary");
            storage.remove_string("settings");
            storage.flush();
            self.clear_cache = false;
            log::info!("Cleared cache");
        }

        eframe::set_value(storage, "statement", &self.statement);
        eframe::set_value(storage, "budget", &self.budget);
        eframe::set_value(storage, "summary", &self.summary);
        eframe::set_value(storage, "settings", &self.settings);
    }

    fn auto_save_interval(&self) -> core::time::Duration {
        core::time::Duration::from_secs(1)
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        ui.ctx().set_theme(self.settings.theme);

        while let Ok(file) = self.rx.try_recv() {
            match file {
                FileIo::Import(table) => match table {
                    Ok(table) => match table.kind {
                        crate::table::TableKind::Budget => self.budget = table,
                        crate::table::TableKind::Statement => self.statement = table,
                        crate::table::TableKind::Summary => self.summary = table,
                    },
                    Err(e) => {
                        self.error = Some(e.to_string());
                    }
                },
                FileIo::Export(result) => {
                    if let Err(e) = result {
                        self.error = Some(e.to_string());
                    }
                }
            }
        }

        Self::menu(ui);

        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.weak(format!("Version {}", env!("CARGO_PKG_VERSION")));
            });
        });

        self.navigation(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

            if let Err(e) = match self.settings.current_tab {
                Tabs::Statement => self.display_statement_tab(ui),
                Tabs::Summary => self.display_summary_tab(ui),
                Tabs::Budget => self.display_budget_tab(ui),
                Tabs::Settings => self.display_settings(ui, frame),
            } {
                match e {
                    BudgyError::Polars(e) => self.error = Some(format!("Polars Error: {e}")),
                    BudgyError::EmptyFile => self.error = Some("File is empty".to_owned()),
                    BudgyError::File(e) => self.error = Some(format!("File Error: {e}")),
                    BudgyError::NoDataFrame(name) => {
                        self.error = Some(format!("Missing Dataframe: {name}"));
                    }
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
