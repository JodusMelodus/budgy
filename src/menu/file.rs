use crate::app::Budgy;

impl Budgy {
    pub fn file_menu(ui: &mut egui::Ui) {
        ui.set_width(180.0);
        ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

        #[cfg(not(target_arch = "wasm32"))]
        if ui.button("Exit").clicked() {
            ui.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
