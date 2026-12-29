use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WholeRecordFloatVacuumMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    StorageUnavailable { reason: String },
    VacuumFailed { reason: String },
    ClaimReleaseFailed { reason: String },
    StampFailed { reason: String },
}

impl std::fmt::Display for WholeRecordFloatVacuumMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageUnavailable { reason } => write!(
                f,
                "whole-record float vacuum migration: storage unavailable — {reason}"
            ),
            Self::VacuumFailed { reason } => {
                write!(f, "whole-record float vacuum migration: vacuum failed — {reason}")
            }
            Self::ClaimReleaseFailed { reason } => write!(
                f,
                "whole-record float vacuum migration: claim release failed — {reason}"
            ),
            Self::StampFailed { reason } => write!(
                f,
                "whole-record float vacuum migration: estate-format stamp failed — {reason}"
            ),
        }
    }
}

impl std::error::Error for WholeRecordFloatVacuumMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for WholeRecordFloatVacuumMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
