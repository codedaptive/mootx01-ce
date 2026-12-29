// JevJudgeSettingError: a refused Jev judge setting change.

/// A refused Jev judge setting change. No case carries the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JevJudgeSettingError {
    /// A switch value other than `on` or `off`.
    UnknownSwitch,
    /// A key that is empty or only whitespace.
    EmptyKey,
    /// A key holding a character outside visible ASCII (it goes into an HTTP
    /// header).
    InvalidKey,
    /// A key and a clear in one change.
    KeyAndClear,
    /// A change that names nothing.
    NothingToChange,
    /// A key for an estate that would store it readable on disk, without the
    /// opt-in (ruling J4 B).
    PlaintextKeyRefused,
    /// A Jev row through a generic setter: only `set_jev_judge` writes them.
    JevRowNeedsJevSetter,
    /// The preferences table could not be read or written; the storage's reason.
    Storage(String),
}

impl std::fmt::Display for JevJudgeSettingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownSwitch => f.write_str("fact_judge_jev.switch must be on or off"),
            Self::EmptyKey => f.write_str("the Jev key is empty"),
            Self::InvalidKey => f.write_str("the Jev key must be visible ASCII characters, with no spaces"),
            Self::KeyAndClear => f.write_str("set a Jev key or clear it, not both"),
            Self::NothingToChange => f.write_str("name the switch, a key or a key clear"),
            Self::PlaintextKeyRefused => f.write_str("this estate stores its preferences in clear (a plaintext estate, or PostgreSQL without row encryption), so the Jev key would be readable on disk; pass --allow-plaintext-key to store it anyway"),
            Self::JevRowNeedsJevSetter => f.write_str("the Jev judge rows are written only through the Jev judge setting"),
            Self::Storage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for JevJudgeSettingError {}
