use crate::extra_ui::ResponseExt as _;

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

pub trait UiExt {
    fn message_dialog(
        &self,
        title: &str,
        message: &str,
        kind: MessageDialogKind,
        buttons: MessageDialogButtons,
    ) -> Option<MessageDialogResponse>;
}

impl UiExt for egui::Ui {
    fn message_dialog(
        &self,
        title: &str,
        message: &str,
        kind: MessageDialogKind,
        buttons: MessageDialogButtons,
    ) -> Option<MessageDialogResponse> {
        egui::Modal::new(egui::Id::new(format!("{title}{message}")))
            .show(self.ctx(), |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(20))
                    .show(ui, |ui| {
                        ui.set_width(300.0);
                        ui.spacing_mut().button_padding = egui::vec2(12.0, 8.0);

                        ui.horizontal(|ui| {
                            ui.heading(format!(
                                "{} {title}",
                                match kind {
                                    MessageDialogKind::Info => "ℹ️",
                                    MessageDialogKind::Error => "⛔",
                                    MessageDialogKind::Warning => "⚠️",
                                }
                            ));

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .button("📄")
                                        .point()
                                        .on_hover_text("Copy message")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(message.to_owned());
                                    }
                                },
                            );
                        });
                        ui.separator();
                        ui.add_space(8.0);
                        ui.label(message);
                        ui.add_space(12.0);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                    })
                    .inner
            })
            .inner
            .inner
    }
}
