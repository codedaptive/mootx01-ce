/// One violated rule. A subject may violate several at once; the
/// validator reports all of them so a producer can fix in one pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectViolation {
    /// Empty (or whitespace-only) subject. Absence is spelled NULL, never "".
    Empty,
    /// Over the character cap (payload: actual count).
    TooLong(usize),
    /// Contains a newline — the dense row is one line by contract.
    Multiline,
    /// Leading/trailing whitespace — the row renderer never trims.
    Untrimmed,
    /// Starts with a narrative frame (payload: the matched prefix).
    /// A subject states the claim, it does not introduce itself.
    NarrativeFrame(&'static str),
}
