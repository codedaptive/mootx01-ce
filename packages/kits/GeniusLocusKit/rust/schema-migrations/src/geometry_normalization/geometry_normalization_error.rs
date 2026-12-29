use persistence_kit::StorageError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug)]
pub enum GeometryNormalizationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
    SchemaReplay {
        kind: String,
        name: String,
        error: rusqlite::Error,
    },
    SqliteInitialize(StorageError),
    SiblingReserveNonZero(i32),
}

impl std::fmt::Display for GeometryNormalizationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Io(e) => write!(f, "geometry normalization I/O error: {e}"),
            Self::Sqlite(e) => write!(f, "geometry normalization SQLite error: {e}"),
            Self::SchemaReplay { kind, name, error } => write!(
                f,
                "geometry normalization SQLite error replaying {kind} \"{name}\": {error}"
            ),
            Self::SqliteInitialize(e) => write!(f, "{e}"),
            Self::SiblingReserveNonZero(v) => {
                write!(
                    f,
                    "geometry normalization: sibling reserve={v} after export (expected 0)"
                )
            }
        }
    }
}

impl std::error::Error for GeometryNormalizationError {}

impl From<StorageError> for GeometryNormalizationError {
    fn from(e: StorageError) -> Self {
        Self::SqliteInitialize(e)
    }
}

impl From<rusqlite::Error> for GeometryNormalizationError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sqlite(e)
    }
}

impl From<std::io::Error> for GeometryNormalizationError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
