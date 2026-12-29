use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreferenceSeedMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    StorageUnavailable { reason: String },
    SettingWriteFailed { reason: String },
    TableCreateFailed { reason: String },
    StampFailed { reason: String },
}

impl std::fmt::Display for PreferenceSeedMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageUnavailable { reason } => write!(
                f,
                "preference-seed migration: storage unavailable — {reason}"
            ),
            Self::SettingWriteFailed { reason } => write!(
                f,
                "preference-seed migration: setting write failed — {reason}"
            ),
            Self::TableCreateFailed { reason } => write!(
                f,
                "preference-seed migration: recall_ratings table create failed — {reason}"
            ),
            Self::StampFailed { reason } => write!(
                f,
                "preference-seed migration: estate-format stamp failed — {reason}"
            ),
        }
    }
}

impl std::error::Error for PreferenceSeedMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for PreferenceSeedMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
