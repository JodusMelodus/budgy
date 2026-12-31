use std::sync::Mutex;
use wasm_bindgen::prelude::wasm_bindgen;

static INBOX: Mutex<Vec<(String, Vec<u8>)>> = Mutex::new(Vec::new());
static CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

pub fn register_context(ctx: &egui::Context) {
    *CTX.lock().expect("Failed to lock") = Some(ctx.clone());
}

#[wasm_bindgen]
pub fn push_file(name: String, bytes: Vec<u8>) {
    INBOX.lock().expect("Failed to lock").push((name, bytes));

    if let Some(ctx) = CTX.lock().expect("Failed to lock").as_ref() {
        ctx.request_repaint();
    }
}

pub fn take_files() -> Vec<(String, Vec<u8>)> {
    std::mem::take(&mut *INBOX.lock().expect("Failed to lock"))
}
