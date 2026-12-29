//! The negation and revision-marker lexicons, read together as one
//! table (S-537).

/// Standalone negation cue tokens.
/// (bare "no" deliberately excluded — too common in benign contexts).
pub(super) const NEGATION_TOKENS: &[&str] = &["not", "never", "without", "stopped", "cannot"];

/// Negation cue bigrams (adjacent token pairs). Contractions split at
/// the apostrophe under the tokenizer contract.
pub(super) const NEGATION_BIGRAMS: &[&str] = &[
    "isn t", "aren t", "wasn t", "weren t", "won t", "don t", "doesn t",
    "didn t", "couldn t", "shouldn t", "wouldn t", "hasn t", "haven t",
    "no longer",
];

/// Revision/supersession marker tokens.
pub(super) const MARKER_TOKENS: &[&str] = &[
    "deprecated", "superseded", "replaced", "obsolete", "reverted",
    "cancelled", "canceled", "renamed", "retracted",
];

/// Revision/supersession marker bigrams.
pub(super) const MARKER_BIGRAMS: &[&str] = &["instead of", "moved to", "changed to", "switched to"];
