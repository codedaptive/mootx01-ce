use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexCompositionColumnDropMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    StorageUnavailable { reason: String },
    LadderFailed { reason: String },
    StampFailed { reason: String },
}

impl std::fmt::Display for IndexCompositionColumnDropMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageUnavailable { reason } => write!(
                f,
                "index-composition column-drop migration: storage unavailable — {reason}"
            ),
            Self::LadderFailed { reason } => write!(
                f,
                "index-composition column-drop migration: checkpoint ladder failed — {reason}"
            ),
            Self::StampFailed { reason } => write!(
                f,
                "index-composition column-drop migration: estate-format stamp failed — {reason}"
            ),
        }
    }
}

impl std::error::Error for IndexCompositionColumnDropMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for IndexCompositionColumnDropMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
