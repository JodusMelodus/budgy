use crate::{
    app::{Budgy, BudgyError},
    extra_ui::Title as _,
};

impl Budgy {
    #[expect(clippy::unnecessary_wraps)]
    #[expect(clippy::unused_self)]
    pub fn display_dashboard(&self, ui: &mut egui::Ui) -> Result<(), BudgyError> {
        ui.title("Dashboard");
        ui.separator();
        Ok(())
    }
}
