use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivationCoordinationMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    UnsupportedFormat(Option<EstateFormatVersion>),
    InconsistentBinding(String),
    Storage(String),
}

impl std::fmt::Display for DerivationCoordinationMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(reason) => f.write_str(reason),
            Self::UnsupportedFormat(Some(found)) => write!(f, "unsupportedFormat({found})"),
            Self::UnsupportedFormat(None) => f.write_str("unsupportedFormat(nil)"),
            Self::InconsistentBinding(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for DerivationCoordinationMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for DerivationCoordinationMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
