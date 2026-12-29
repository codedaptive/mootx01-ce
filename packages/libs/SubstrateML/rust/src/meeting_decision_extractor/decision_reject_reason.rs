//! `DecisionRejectReason`: Why a line resolved to Unknown.

/// Why a line resolved to Unknown. Stable spellings — these appear in
/// extraction reports and tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionRejectReason {
    /// The entity slot is a pronoun ("he", "they", "it", ...) — F11.
    PronounEntity,
    /// The dimension has no registered rule: `rule_for_dimension` returns
    /// None, and None never proves.
    UnregisteredDimension,
    /// The rule's normalizer refused the value — F10 shape.
    ParseAmbiguous,
    /// The line carries a quoted span — reported text, not a decision (F12).
    QuotedSpan,
    /// Hypothetical/reported-speech marker — F12.
    HypotheticalMarker,
    /// More than one `=` on the line.
    MultipleEquals,
    /// The line matches no accepted form at all.
    NoGrammarMatch,
}
