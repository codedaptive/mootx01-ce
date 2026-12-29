/// RAII scratch SQLite estate. Deletes the database file and its WAL and SHM
/// siblings on drop, so a failed assertion does not leave files behind.
pub(crate) struct ScratchDb {
    path: String,
}

impl ScratchDb {
    pub(crate) fn new(label: &str) -> Self {
        let name = format!("ck_telemetry_{label}_{}.db", uuid::Uuid::new_v4().simple());
        let path = std::env::temp_dir()
            .join(name)
            .to_string_lossy()
            .into_owned();
        ScratchDb { path }
    }

    pub(crate) fn path(&self) -> &str {
        &self.path
    }
}

impl Drop for ScratchDb {
    fn drop(&mut self) {
        for suffix in &["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.path, suffix));
        }
    }
}
