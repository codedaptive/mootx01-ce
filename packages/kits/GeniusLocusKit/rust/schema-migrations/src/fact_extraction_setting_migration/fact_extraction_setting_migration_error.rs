use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactExtractionSettingMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    StorageUnavailable { reason: String },
    SettingWriteFailed { reason: String },
    StampFailed { reason: String },
}

impl std::fmt::Display for FactExtractionSettingMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageUnavailable { reason } => write!(
                f,
                "fact-extraction-setting migration: storage unavailable — {reason}"
            ),
            Self::SettingWriteFailed { reason } => write!(
                f,
                "fact-extraction-setting migration: setting write failed — {reason}"
            ),
            Self::StampFailed { reason } => write!(
                f,
                "fact-extraction-setting migration: estate-format stamp failed — {reason}"
            ),
        }
    }
}

impl std::error::Error for FactExtractionSettingMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for FactExtractionSettingMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
