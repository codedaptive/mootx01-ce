use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactCanonicalValueMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    UnsupportedFormat(Option<EstateFormatVersion>),
    Storage(String),
    IncompleteSchema,
}

impl std::fmt::Display for FactCanonicalValueMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(reason) => f.write_str(reason),
            Self::UnsupportedFormat(Some(found)) => write!(f, "unsupportedFormat({found})"),
            Self::UnsupportedFormat(None) => f.write_str("unsupportedFormat(nil)"),
            Self::IncompleteSchema => f.write_str("incompleteSchema"),
        }
    }
}

impl std::error::Error for FactCanonicalValueMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for FactCanonicalValueMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
