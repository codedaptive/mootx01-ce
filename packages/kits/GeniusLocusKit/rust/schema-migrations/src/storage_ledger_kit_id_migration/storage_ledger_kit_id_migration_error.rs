use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageLedgerKitIdMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    StorageUnavailable { reason: String },
    RenameFailed { kit_id: String, reason: String },
    StampFailed { reason: String },
}

impl std::fmt::Display for StorageLedgerKitIdMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageUnavailable { reason } => {
                write!(f, "storage-ledger kit-id migration: storage unavailable — {reason}")
            }
            Self::RenameFailed { kit_id, reason } => write!(
                f,
                "storage-ledger kit-id migration: ledger rename of {kit_id} failed — {reason}"
            ),
            Self::StampFailed { reason } => {
                write!(f, "storage-ledger kit-id migration: estate-format stamp failed — {reason}")
            }
        }
    }
}

impl std::error::Error for StorageLedgerKitIdMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for StorageLedgerKitIdMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
