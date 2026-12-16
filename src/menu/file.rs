use crate::app::Budgy;
#[cfg(not(target_arch = "wasm32"))]
use crate::extra_ui::UiExt as _;

impl Budgy {
    pub fn file_menu(ui: &mut egui::Ui) {
        ui.set_width(180.0);
        ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::app::shortcuts::ALT_F4;

            if ui.button_with_shortcut("Exit", ALT_F4).clicked() {
                ui.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
