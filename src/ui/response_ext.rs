pub trait ResponseExt {
    fn point(self) -> Self;
}

impl ResponseExt for egui::Response {
    fn point(self) -> Self {
        self.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}
