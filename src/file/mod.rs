use crate::{table::Table, types::BudgyError};

mod export;
mod import;

pub use export::export_file;

pub enum FileIo {
    Import(Result<Table, BudgyError>),
    Export(Result<(), std::io::Error>),
}

fn execute_async<F: std::future::Future<Output = ()> + 'static>(f: F) {
    wasm_bindgen_futures::spawn_local(f);
}
