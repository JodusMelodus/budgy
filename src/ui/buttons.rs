use crate::ui::ResponseExt as _;

pub trait ButtonExt {
    fn icon_button(&mut self, icon: &str, tooltip: &str) -> egui::Response;
    fn icon_toggle(&mut self, icon: &str, tooltip: &str, selected: &mut bool) -> egui::Response;
}

impl ButtonExt for egui::Ui {
    fn icon_button(&mut self, icon: &str, tooltip: &str) -> egui::Response {
        self.button(egui::RichText::new(icon).size(15.0))
            .on_hover_text(tooltip)
            .point()
    }

    fn icon_toggle(&mut self, icon: &str, tooltip: &str, selected: &mut bool) -> egui::Response {
        self.toggle_value(selected, egui::RichText::new(icon).size(15.0))
            .on_hover_text(tooltip)
            .point()
    }
}
