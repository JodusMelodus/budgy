use crate::{table::Table, types::BudgyError};

mod export;
mod import;

pub use export::export_file;

#[expect(clippy::large_enum_variant)]
pub enum FileIo {
    Import(Result<Table, BudgyError>),
    Export(Result<(), std::io::Error>),
}

#[cfg(target_arch = "wasm32")]
fn execute_async<F: std::future::Future<Output = ()> + 'static>(f: F) {
    wasm_bindgen_futures::spawn_local(f);
}

#[cfg(not(target_arch = "wasm32"))]
fn execute_async<F: std::future::Future<Output = ()> + Send + 'static>(f: F) {
    std::thread::spawn(move || pollster::block_on(f));
}
