//! `Drop` for `TestDatabase`: queue the database's cleanup without waiting.

use super::database_cleanup::{database_dropper, DatabaseCleanup};
use super::TestDatabase;

impl Drop for TestDatabase {
    /// Queue best-effort cleanup without waiting for the DROP's checkpoint.
    /// `WITH (FORCE)` ends any connection a storage or raw client still holds.
    fn drop(&mut self) {
        if database_dropper(&self.base_url).send(DatabaseCleanup::Drop {
            base_url: self.base_url.clone(),
            name: self.name.clone(),
            finished: None,
        }).is_err() {
            eprintln!("PostgreSQL test cleanup queue unavailable for {}", self.name);
        }
    }
}
