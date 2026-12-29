//! The estates the upgrade schema step's tests start from, shared by the unit
//! tests in commands/upgrade_audit_chronology_tests.rs and the integration
//! target tests/integration/upgrade_schema_step_order.rs: the reserve-12 owner
//! fixture's path, a SQLite storage over a file, and a current estate.

use std::path::{Path, PathBuf};

use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};

/// PersistenceKit's historical reserve-12 estate: 12 reserved bytes per page
/// and no migration ledger.
pub fn reserve12_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite")
}

/// A SQLite storage over the file at `path`, under a fresh estate id.
pub fn sqlite(path: &Path) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap()
}

/// Creates a current estate at `path`, as the preference commands open one.
pub fn create_estate(path: &Path) -> Result<(), String> {
    crate::commands::preference::open_estate(path).map(drop)
}
