// CONVERSATION_CUES: the cue substrings Route 1's predicate looks for.

/// Cue substrings, kept as one list. Leading spaces on the verb cues keep
/// "unsaid" and "unasked" from matching.
pub const CONVERSATION_CUES: &[&str] = &[
    " said", " says", " told", " asked", " replied", " mentioned",
    "what did", "who said", "conversation", "transcript", "chat",
    "session", "meeting", "call with", "discussed",
];
