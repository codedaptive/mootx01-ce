// EstateSettingError: a refused or failed estate setting write.

/// A refused or failed estate setting write.
#[derive(Debug, Clone, PartialEq)]
pub enum EstateSettingError {
    /// The key is not in [`EstateSettingKeys`]; nothing was written.
    NotASetting(String),
    /// The key is `feature_preference.fact-extraction`, which the table's
    /// setters refuse: its `enabled` is changed only through
    /// `set_fact_extraction_enabled`; nothing was written.
    WrittenOnlyBySetter(String),
    /// The storage error.
    Storage(String),
}

impl std::fmt::Display for EstateSettingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotASetting(key) => write!(f, "'{key}' is not an estate setting"),
            Self::WrittenOnlyBySetter(key) => write!(f, "'{key}' is set only through set_fact_extraction_enabled"),
            Self::Storage(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for EstateSettingError {}
