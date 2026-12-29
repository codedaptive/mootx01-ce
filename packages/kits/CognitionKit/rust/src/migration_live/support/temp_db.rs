use uuid::Uuid;

/// RAII guard that deletes the SQLite file and its WAL and SHM siblings on drop.
pub(in crate::migration_live) struct TempDb {
    path: String,
}

impl TempDb {
    pub(in crate::migration_live) fn new(label: &str) -> Self {
        let name = format!("ck_sqlite_{label}_{}.db", Uuid::new_v4().simple());
        let path = std::env::temp_dir()
            .join(name)
            .to_string_lossy()
            .into_owned();
        TempDb { path }
    }

    pub(in crate::migration_live) fn path(&self) -> &str {
        &self.path
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in &["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.path, suffix));
        }
    }
}
