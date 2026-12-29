//! `ProposedContradiction`: A `contradicts` tunnel the hunter proposed this pass.

/// A `contradicts` tunnel the hunter proposed this pass.
#[derive(Debug, Clone, PartialEq)]
pub struct ProposedContradiction {
    pub tunnel_id: String,
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    /// `ConflictCueKind` wire string ("negation_asymmetry", ...).
    pub cue_kind: String,
    pub score: f32,
}
