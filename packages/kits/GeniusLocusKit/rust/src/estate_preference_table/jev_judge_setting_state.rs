// JevJudgeSettingState: what a read of the Jev judge setting shows.

/// What a read of the Jev judge setting shows: the switch in force, where it
/// came from, and whether a key is set. Never the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JevJudgeSettingState {
    /// `on` or `off`: the switch in force (unset, or a stored value that names
    /// nothing, is off).
    pub judge: &'static str,
    /// `setting` (the row holds on or off), `default` (no row) or `refused`
    /// (the row names nothing; the judge stays off).
    pub origin: &'static str,
    /// Whether a key row is set.
    pub key_set: bool,
}

impl JevJudgeSettingState {
    /// The one line the command prints: `jev_judge <on|off> (<origin>); key <set|not set>`.
    pub fn line(&self) -> String {
        format!("jev_judge {} ({}); key {}", self.judge, self.origin, if self.key_set { "set" } else { "not set" })
    }
}
