//! The message text of each `V2RegistryError`.
use super::V2RegistryError;

impl std::fmt::Display for V2RegistryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateIdentity(value) => write!(formatter, "duplicate v2 operation identity: {value}"),
            Self::DuplicatePublicName(value) => write!(formatter, "duplicate v2 public tool name: {value}"),
            Self::DuplicateDirectoryRecord(value) => write!(formatter, "duplicate v2 directory record: {value}"),
        }
    }
}
