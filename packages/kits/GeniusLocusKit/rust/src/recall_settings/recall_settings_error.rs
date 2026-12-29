// RecallSettingsError: a refused recall setting.

use corpus_kit::encoder::CrossEncoderEffort;

use super::CandidatePick;

/// A refused recall setting; its `Display` text is the refusal to report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecallSettingsError {
    /// A value that names no effort level.
    UnknownEffort(String),
    /// A value that names no candidate pick.
    UnknownCandidatePick(String),
    /// No estate was installed, so a value could not be persisted.
    NotPersisted,
    /// The preferences table could not be read or written; the storage's reason.
    Storage(String),
}

impl std::fmt::Display for RecallSettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownEffort(_) => write!(f, "recall.effort must be {}", CrossEncoderEffort::SPELLED_LIST),
            Self::UnknownCandidatePick(_) => write!(f, "recall.candidate_pick must be {}", CandidatePick::SPELLED_LIST),
            Self::NotPersisted => f.write_str("recall settings have no estate in this server"),
            Self::Storage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for RecallSettingsError {}
