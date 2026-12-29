//! Inherent impl of `ConflictCueKind`: wire form and contradiction tier.

use super::ConflictCueKind;

impl ConflictCueKind {
    /// Wire-stable string form.
    pub fn as_str(&self) -> &'static str {
        match self {
            ConflictCueKind::ValueDivergence => "value_divergence",
            ConflictCueKind::NegationAsymmetry => "negation_asymmetry",
            ConflictCueKind::MarkerRevision => "marker_revision",
            ConflictCueKind::WordExclusion => "word_exclusion",
            ConflictCueKind::None => "none",
        }
    }

    /// The contradiction tier this cue kind feeds, or `None` for
    /// `ConflictCueKind::None`.
    ///
    /// Tier taxonomy: tier 1 is the typed-KGFact lane — structured
    /// subject/predicate collisions produced elsewhere in the estate,
    /// never by this lexical screen, which is why no variant maps to 1
    /// here. Tier 2 is a CONFLICT CANDIDATE — cheap lexical evidence
    /// that two claims are in tension (`NegationAsymmetry`,
    /// `MarkerRevision`, `WordExclusion`). Tier 3 is DIVERGENCE — the
    /// same template with different values (`ValueDivergence`), the
    /// highest-precision lexical signal.
    pub fn contradiction_tier(&self) -> Option<u8> {
        match self {
            ConflictCueKind::ValueDivergence => Some(3),
            ConflictCueKind::NegationAsymmetry
            | ConflictCueKind::MarkerRevision
            | ConflictCueKind::WordExclusion => Some(2),
            ConflictCueKind::None => None,
        }
    }
}
