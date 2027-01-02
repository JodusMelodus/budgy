use egui::{Align, Layout, Margin, RichText};

pub trait UiExt {
    fn title(&mut self, text: impl Into<String>) -> egui::Response;
    fn caption(&mut self, text: impl Into<String>) -> egui::Response;
    fn settings_item<R>(
        &mut self,
        title: &str,
        description: &str,
        add_contents: impl FnOnce(&mut Self) -> R,
    );
    fn tab<R>(&mut self, scale: f32, add_contents: impl FnOnce(&mut Self) -> R) -> R;
    fn scroll_area<R>(&mut self, id_salt: &str, add_contents: impl FnOnce(&mut Self) -> R) -> R;
    fn table_options<R>(&mut self, add_contents: impl FnOnce(&mut Self) -> R) -> R;
}

impl UiExt for egui::Ui {
    fn title(&mut self, text: impl Into<String>) -> egui::Response {
        self.heading(RichText::new(text).strong())
    }

    fn caption(&mut self, text: impl Into<String>) -> egui::Response {
        self.vertical_centered(|ui| ui.heading(RichText::new(text).strong()));
        self.separator()
    }

    fn settings_item<R>(
        &mut self,
        title: &str,
        description: &str,
        add_contents: impl FnOnce(&mut Self) -> R,
    ) {
        self.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                add_contents(ui);

                ui.vertical(|ui| {
                    ui.title(title);
                    ui.label(description);
                });
            });
        });
        self.separator();
    }

    fn tab<R>(&mut self, scale: f32, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        let rect = self.ctx().content_rect();
        let is_portrait = rect.width() < rect.height();

        self.vertical_centered(|ui| {
            let width = if is_portrait {
                ui.available_width()
            } else {
                ui.available_width() / scale
            };

            ui.allocate_ui_with_layout(
                egui::vec2(width, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(width);
                    add_contents(ui)
                },
            )
            .inner
        })
        .inner
    }

    fn scroll_area<R>(&mut self, id_salt: &str, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        egui::ScrollArea::both()
            .content_margin(Margin::same(10))
            .id_salt(id_salt)
            .show(self, |ui| add_contents(ui))
            .inner
    }

    fn table_options<R>(&mut self, add_contents: impl FnOnce(&mut Self) -> R) -> R {
        let result = self
            .horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
                ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

                add_contents(ui)
            })
            .inner;
        self.separator();
        result
    }
}
