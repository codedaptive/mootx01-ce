// FactQualityLevelError: a refused quality level change.

use super::FactQualityLevelSetting;

/// A refused quality level change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactQualityLevelError {
    /// A kind outside `FactQualityLevelSetting::KINDS`.
    UnknownKind(String),
    /// A level outside `FactQualityLevelSetting::LEVELS`.
    InvalidLevel { kind: String, value: String },
    /// The preferences table could not be read or written; the storage's reason.
    Storage(String),
}

impl std::fmt::Display for FactQualityLevelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownKind(kind) => write!(f, "unknown fact kind '{kind}'"),
            Self::InvalidLevel { kind, value } => write!(
                f,
                "invalid level '{value}' for fact kind '{kind}'; allowed: {}",
                FactQualityLevelSetting::LEVELS.map(|l| l.to_string()).join(", ")
            ),
            Self::Storage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for FactQualityLevelError {}
