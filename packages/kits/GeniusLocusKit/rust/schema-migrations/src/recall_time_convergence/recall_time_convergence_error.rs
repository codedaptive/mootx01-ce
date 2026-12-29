use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecallTimeConvergenceError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(String),
    SchemaOpenedStorage,
}

impl std::fmt::Display for RecallTimeConvergenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(reason) => f.write_str(reason),
            Self::SchemaOpenedStorage => f.write_str("schemaOpenedStorage"),
        }
    }
}

impl std::error::Error for RecallTimeConvergenceError {}

impl From<SchemaUpgradeNotAdmitted> for RecallTimeConvergenceError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
