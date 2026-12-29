// `EstateBackendKind`'s raw-value wire strings, both ways.

use super::EstateBackendKind;

impl EstateBackendKind {
    /// Parse from the raw-value string. Returns `None` for an unknown value.
    pub fn from_raw(s: &str) -> Option<Self> {
        match s {
            "InMemory" => Some(EstateBackendKind::InMemory),
            "SQLite" => Some(EstateBackendKind::Sqlite),
            _ => None,
        }
    }

    /// The raw-value string.
    pub fn raw_value(self) -> &'static str {
        match self {
            EstateBackendKind::InMemory => "InMemory",
            EstateBackendKind::Sqlite => "SQLite",
        }
    }
}
