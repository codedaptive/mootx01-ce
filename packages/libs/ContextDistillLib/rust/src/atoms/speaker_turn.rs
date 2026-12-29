//! `SpeakerTurn`: one speaker turn of a transcript.

/// One dialogue speaker turn.
///
/// Mirrors Python `SpeakerTurn` frozen dataclass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeakerTurn {
    /// Code-point start of the speaker-label line (inclusive).
    pub start: usize,
    /// Code-point end of the turn (exclusive; start of next turn or EOF).
    pub end: usize,
    /// Code-point end of the first (speaker-label) line (exclusive).
    pub first_line_end: usize,
    /// Code-point start of the turn body (after speaker label + whitespace).
    pub body_start: usize,
    /// Lowercased, casefolded speaker name.
    pub speaker: String,
}
