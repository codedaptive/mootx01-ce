use std::path::{Path, PathBuf};

use genius_locus_kit::estate_catalog::{EstateCatalogNames, EstateRecord, EstateRecordKind};

/// Moves a pre-catalog estate, whose files sit flat in the configuration
/// directory, into the default catalog record's directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatLayoutMigration;

impl FlatLayoutMigration {
    /// The estate files `run` moves, in order. The database is last, so an
    /// interrupted move stays pending and the next run finishes it.
    pub const MOVE_ORDER: [&'static str; 11] = [
        EstateCatalogNames::QUEUE,
        EstateCatalogNames::QUEUE_WAL,
        EstateCatalogNames::QUEUE_SHM,
        EstateCatalogNames::VECTORS,
        EstateCatalogNames::DRAIN_LEASE,
        EstateCatalogNames::MANIFEST,
        EstateCatalogNames::PID,
        EstateCatalogNames::LEGACY_ENCRYPTION_OPT_OUT,
        EstateCatalogNames::DATABASE_WAL,
        EstateCatalogNames::DATABASE_SHM,
        EstateCatalogNames::DATABASE,
    ];

    /// Whether a flat estate database sits in `configuration_directory`.
    pub fn pending(configuration_directory: &Path) -> bool {
        Self::flat_database_path(configuration_directory).exists()
    }

    /// Whether a flat estate is pending and `record` is the one it belongs to:
    /// the registered default estate.
    pub fn pending_for_record(configuration_directory: &Path, record: &EstateRecord) -> bool {
        record.kind == EstateRecordKind::Registered
            && record.name == EstateCatalogNames::DEFAULT_ESTATE
            && Self::pending(configuration_directory)
    }

    pub(crate) fn flat_database_path(configuration_directory: &Path) -> PathBuf {
        configuration_directory.join(EstateCatalogNames::DATABASE)
    }
}
