// EstateBackend: the persistence backend of an estate, and its on-file shape.

use serde::Deserialize;
use serde::Serialize;

/// Which persistence backend holds the estate's database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateBackend {
    /// `estate.sqlite` and its sidecars inside the record's directory. The
    /// default; a catalog entry without a `backend` field means this.
    Sqlite,
    Postgresql { connection_string: String },
}

impl EstateBackend {
    /// The word `estatecatalog.json` records for each case.
    pub fn kind_name(&self) -> &'static str {
        match self {
            EstateBackend::Sqlite => "sqlite",
            EstateBackend::Postgresql { .. } => "postgresql",
        }
    }
}

/// The on-file shape of a backend: `{"kind": "sqlite"}` or
/// `{"kind": "postgresql", "connectionString": "..."}`. Spelled out rather
/// than derived on the enum, so the file shape is pinned here.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BackendFile {
    kind: String,
    #[serde(rename = "connectionString", skip_serializing_if = "Option::is_none")]
    connection_string: Option<String>,
}

impl Serialize for EstateBackend {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let file = BackendFile {
            kind: self.kind_name().to_string(),
            connection_string: match self {
                EstateBackend::Sqlite => None,
                EstateBackend::Postgresql { connection_string } => Some(connection_string.clone()),
            },
        };
        file.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for EstateBackend {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let file = BackendFile::deserialize(deserializer)?;
        match (file.kind.as_str(), file.connection_string) {
            ("sqlite", None) => Ok(EstateBackend::Sqlite),
            ("postgresql", Some(s)) if !s.is_empty() => Ok(EstateBackend::Postgresql { connection_string: s }),
            ("sqlite", Some(_)) => Err(D::Error::custom("a sqlite backend carries no connectionString")),
            ("postgresql", _) => Err(D::Error::custom("a postgresql backend needs a non-empty connectionString")),
            (other, _) => Err(D::Error::custom(format!("unknown backend kind '{other}'"))),
        }
    }
}
