use genius_locus_kit_migrations::MigrationChainReport;
use persistence_kit::EstateEncryptionConfig;

use super::{EstateOpening, EstateRegistry};

impl EstateRegistry {
    /// `new_sqlite_for_maintenance_with_report_at` with the caller's `opening`. The
    /// store opens under `EstateEncryptionConfig::plaintext()`.
    pub fn new_sqlite_for_maintenance_with(
        path: &str,
        owner: &str,
        opening: EstateOpening,
        now_millis: i64,
    ) -> Result<(Self, MigrationChainReport), String> {
        Self::open_sqlite(path, owner, opening, EstateEncryptionConfig::plaintext(), true, now_millis)
            .map(|(registry, report, _created)| (registry, report))
    }
}
