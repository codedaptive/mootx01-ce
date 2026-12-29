use super::sync_direction::SyncDirection;

impl std::fmt::Display for SyncDirection {
    /// Writes the camelCase names: "bidirectional", "pushOnly", "pullOnly".
    /// `{:?}` gives PascalCase, so it is not a substitute.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncDirection::Bidirectional => write!(f, "bidirectional"),
            SyncDirection::PushOnly => write!(f, "pushOnly"),
            SyncDirection::PullOnly => write!(f, "pullOnly"),
        }
    }
}
