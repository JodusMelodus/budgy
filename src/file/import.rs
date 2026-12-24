use crate::{
    app::Budgy,
    file::{FileIo, execute_async},
    table::Table,
};

impl Budgy {
    pub fn import_file(&self) {
        let tx = self.tx.clone();

        log::info!("Importing file...");

        execute_async(async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("CSV Files", &["csv"])
                .pick_file()
                .await
            else {
                return;
            };

            log::info!("Imported {} successfully!", file.file_name());

            if let Err(e) = tx.send(FileIo::Import(Table::from_import_file(
                file.file_name(),
                file.read().await,
            ))) {
                log::error!("Failed to send imported file: {e}");
            }
        });
    }
}
