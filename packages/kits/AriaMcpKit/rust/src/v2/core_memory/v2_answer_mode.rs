/// Response shape for `moot_memory_search`. Unknown values fail closed at decode
/// with -32602 INVALID_PARAMS and the exact message "Unknown answer: <value>.
/// Valid: never, always, auto".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2AnswerMode {
    /// Dense rows only; no synthesis block emitted (default).
    Never,
    /// Compose a GroundedSynthesis answer block plus the row list.
    Always,
    /// Let the packager's confidence gate decide the response level.
    Auto,
}
