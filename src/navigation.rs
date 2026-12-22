use strum::IntoEnumIterator as _;

use crate::{app::Budgy, extra_ui::ResponseExt as _, tabs::Tabs};

trait NavigationUi {
    fn navigation_option(
        &mut self,
        text: String,
        on_hover_text: impl Into<egui::WidgetText>,
        selected: bool,
    ) -> egui::Response;
}

impl NavigationUi for egui::Ui {
    fn navigation_option(
        &mut self,
        text: String,
        on_hover_text: impl Into<egui::WidgetText>,
        selected: bool,
    ) -> egui::Response {
        self.add(egui::Button::new(egui::RichText::new(text).size(15.0)).selected(selected))
            .on_hover_text(on_hover_text)
            .point()
    }
}

impl Budgy {
    pub fn navigation(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("navigation")
            .exact_size(if self.settings.navigation_collapsed {
                50.0
            } else {
                180.0
            })
            .resizable(false)
            .show(ui, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(10.0, 10.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    for tab in Tabs::iter() {
                        if ui
                            .navigation_option(
                                if self.settings.navigation_collapsed {
                                    format!("{tab}")
                                } else {
                                    format!("{tab:?}")
                                },
                                format!("{tab:?}"),
                                self.settings.current_tab == tab,
                            )
                            .clicked()
                        {
                            self.settings.current_tab = tab;
                        }
                    }
                });
            });
    }
}
