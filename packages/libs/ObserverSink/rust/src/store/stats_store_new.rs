//! `StatsStore::new` and the test-only seed-race hook setter `set_seed_hook`.

use std::sync::Arc;

use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

use super::admission_gate::AdmissionGate;
use super::StatsStore;

impl StatsStore {
    // MARK: - Initialisation

    /// Create a `StatsStore` backed by a SQLite database at `path`.
    ///
    /// The new instance is `created`: every I/O method returns the not-open
    /// refusal until `open()` succeeds.
    ///
    /// - `path`: Filesystem path to the SQLite database file. Created if absent.
    pub fn new(path: &str) -> Result<Self, persistence_kit::StorageError> {
        let storage = SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string(),
                // Let writers in other processes take turns instead of failing at once with BUSY.
                busy_timeout_secs: 5.0,
            },
        ))?;
        Ok(StatsStore {
            storage: Arc::new(storage),
            gate: AdmissionGate::default(),
            #[cfg(any(test, feature = "test-seams"))]
            seed_hook: None,
        })
    }

    /// Test seam for the control-row seed race (SPEC §4.3): install the hook
    /// `seed_control_if_absent` runs with the key being seeded, after its existence
    /// check and before its transaction.
    ///
    /// Compiled only into this crate's tests and into builds with the `test-seams`
    /// feature; production never sets it.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_seed_hook(&mut self, hook: Box<dyn Fn(&str) + Send + Sync>) {
        self.seed_hook = Some(hook);
    }
}
