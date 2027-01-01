use std::sync::Mutex;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = checkForUpdate)]
    fn check_for_update() -> js_sys::Promise;
}

pub static UPDATE_STATUS: Mutex<Option<String>> = Mutex::new(None);

pub fn start_update_check(ctx: egui::Context) {
    *UPDATE_STATUS.lock().expect("Failed to lock UPDATE_STATUS") = Some("Checking...".into());
    wasm_bindgen_futures::spawn_local(async move {
        let msg = match JsFuture::from(check_for_update()).await {
            Ok(v) => match v.as_string().as_deref() {
                Some("updating") => "Updating...",
                Some("up-to-date") => "You're on the latest version",
                _ => "Updates aren't supported here",
            },
            Err(_) => "Update check failed",
        };
        *UPDATE_STATUS.lock().expect("Failed to lock UPDATE_STATUS") = Some(msg.into());
        ctx.request_repaint();
    });
}
