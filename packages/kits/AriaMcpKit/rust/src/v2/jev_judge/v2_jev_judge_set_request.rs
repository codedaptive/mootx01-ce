/// A set call: turn the judge off, clear the key, or both. Never turns the
/// judge on and never takes a key (both CLI-only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2JevJudgeSetRequest {
    /// `off` when given; nothing else is accepted.
    pub judge: Option<String>,
    pub clear_key: bool,
}
