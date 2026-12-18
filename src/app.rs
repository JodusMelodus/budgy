use rfd::{MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::{
    app::shortcuts::CTRL_E,
    file::ImportFile,
    settings::Settings,
    tabs::Tabs,
    types::{BudgyError, TableState},
};

pub mod shortcuts {
    use egui::{Key, KeyboardShortcut, Modifiers};

    pub const CTRL_E: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::E);
    #[cfg(not(target_arch = "wasm32"))]
    pub const ALT_F4: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::F4);
}

pub struct Budgy {
    pub statement: TableState,
    pub budget: TableState,
    pub summary: TableState,
    // File picking
    pub tx: Sender<ImportFile>,
    rx: Receiver<ImportFile>,
    pub error: Option<String>,
    pub clear_cache: bool,
    pub settings: Settings,
}

impl Budgy {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();

        let (statement, budget, summary, settings) = if let Some(storage) = cc.storage {
            (
                eframe::get_value::<TableState>(storage, "statement").unwrap_or_default(),
                eframe::get_value::<TableState>(storage, "budget").unwrap_or_default(),
                eframe::get_value::<TableState>(storage, "summary").unwrap_or_default(),
                eframe::get_value::<Settings>(storage, "settings").unwrap_or_default(),
            )
        } else {
            (
                TableState::default(),
                TableState::default(),
                TableState::default(),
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
            self.statement = TableState::default();
            self.budget = TableState::default();
            self.summary = TableState::default();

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

        if ui.ctx().input_mut(|i| i.consume_shortcut(&CTRL_E)) {
            self.export_csv()
                .map_err(|e| self.error = Some(e.to_string()))
                .ok();
        }

        while let Ok(file) = self.rx.try_recv() {
            match file.file_type {
                crate::file::BudgyFileType::Budget => {
                    self.budget =
                        TableState::from_file(file).expect("Failed to load budget from file");
                }
                crate::file::BudgyFileType::Statement => {
                    self.statement =
                        TableState::from_file(file).expect("Failed to load statement from file");
                }
                crate::file::BudgyFileType::Summary => {
                    self.summary =
                        TableState::from_file(file).expect("Failed to load summary from file");
                }
            }
        }

        Self::menu(ui);

        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.weak(format!("Budgy version {}", env!("CARGO_PKG_VERSION")));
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
                    BudgyError::MissingFrame(e) => {
                        self.error = Some(format!("Missing Frame: {e}"));
                    }
                    BudgyError::FileError(e) => self.error = Some(format!("File Error: {e}")),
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
