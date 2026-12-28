use crate::ui::ResponseExt as _;

#[expect(dead_code)]
pub enum MessageDialogKind {
    Info,
    Error,
    Warning,
}

#[expect(dead_code)]
pub enum MessageDialogButtons {
    Ok,
    OkCancel,
    YesNo,
    Cancel,
    YesCancel,
    Custom(&'static [&'static str]),
}

#[expect(dead_code)]
#[derive(Debug)]
pub enum MessageDialogResponse {
    Ok,
    Cancel,
    Yes,
    No,
    Custom(String),
}

pub trait MessageDialog {
    fn message_dialog(
        &self,
        title: &str,
        add_contents: impl FnOnce(&mut Self),
        kind: MessageDialogKind,
        buttons: MessageDialogButtons,
    ) -> Option<MessageDialogResponse>;
}

impl MessageDialog for egui::Ui {
    fn message_dialog(
        &self,
        title: &str,
        add_contents: impl FnOnce(&mut Self),
        kind: MessageDialogKind,
        buttons: MessageDialogButtons,
    ) -> Option<MessageDialogResponse> {
        egui::Modal::new(egui::Id::new(title))
            .show(self.ctx(), |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(20))
                    .show(ui, |ui| {
                        let rect = ui.ctx().content_rect();
                        ui.set_height(rect.height() / 3.0);
                        if rect.width() < rect.height() {
                            ui.set_width(rect.width() - 100.0);
                        } else {
                            ui.set_width(300.0);
                        }
                        ui.horizontal(|ui| {
                            ui.heading(format!(
                                "{} {title}",
                                match kind {
                                    MessageDialogKind::Info => "ℹ️",
                                    MessageDialogKind::Error => "⛔",
                                    MessageDialogKind::Warning => "⚠️",
                                }
                            ));
                        });
                        ui.separator();
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical()
                            .id_salt(title)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                add_contents(ui);
                            });
                        ui.add_space(12.0);
                        ui.spacing_mut().button_padding = egui::vec2(12.0, 8.0);
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                                match buttons {
                                    MessageDialogButtons::Ok => {
                                        if ui.button("Ok").point().clicked() {
                                            Some(MessageDialogResponse::Ok)
                                        } else {
                                            None
                                        }
                                    }
                                    MessageDialogButtons::OkCancel => {
                                        if ui.button("Cancel").point().clicked() {
                                            Some(MessageDialogResponse::Cancel)
                                        } else if ui.button("Ok").point().clicked() {
                                            Some(MessageDialogResponse::Ok)
                                        } else {
                                            None
                                        }
                                    }
                                    MessageDialogButtons::YesNo => {
                                        if ui.button("No").point().clicked() {
                                            Some(MessageDialogResponse::No)
                                        } else if ui.button("Yes").point().clicked() {
                                            Some(MessageDialogResponse::Yes)
                                        } else {
                                            None
                                        }
                                    }
                                    MessageDialogButtons::Cancel => {
                                        if ui.button("Cancel").point().clicked() {
                                            Some(MessageDialogResponse::Cancel)
                                        } else {
                                            None
                                        }
                                    }
                                    MessageDialogButtons::Custom(items) => {
                                        let mut response = None;
                                        for item in items {
                                            if ui.button(*item).point().clicked() {
                                                response = Some(MessageDialogResponse::Custom(
                                                    item.to_string(),
                                                ));
                                            }
                                        }
                                        response
                                    }
                                    MessageDialogButtons::YesCancel => {
                                        if ui.button("Cancel").point().clicked() {
                                            Some(MessageDialogResponse::Cancel)
                                        } else if ui.button("Yes").point().clicked() {
                                            Some(MessageDialogResponse::Yes)
                                        } else {
                                            None
                                        }
                                    }
                                }
                            })
                            .inner
                        })
                    })
                    .inner
            })
            .inner
            .inner
    }
}
