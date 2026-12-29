use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanonicalPayloadConvergenceError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(String),
}

impl std::fmt::Display for CanonicalPayloadConvergenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for CanonicalPayloadConvergenceError {}

impl From<SchemaUpgradeNotAdmitted> for CanonicalPayloadConvergenceError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
