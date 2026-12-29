use std::fmt;
use std::path::{Path, PathBuf};

use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

/// Why a flat layout move or reclaim stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlatLayoutMigrationError {
    /// The caller holds no upgrade admission. Nothing was touched.
    NotAdmitted(SchemaUpgradeNotAdmitted),
    /// A filesystem step failed at `path`.
    Io { path: PathBuf, detail: String },
}

impl FlatLayoutMigrationError {
    pub(crate) fn io(path: &Path, error: std::io::Error) -> Self {
        Self::Io { path: path.to_path_buf(), detail: error.to_string() }
    }
}

impl fmt::Display for FlatLayoutMigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => write!(f, "{error}"),
            Self::Io { path, detail } => write!(f, "the flat layout move failed at {}: {detail}", path.display()),
        }
    }
}

impl std::error::Error for FlatLayoutMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for FlatLayoutMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
