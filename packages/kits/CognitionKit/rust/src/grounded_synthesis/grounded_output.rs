use neuron_kit::ContextDocument;

/// Recipe output: the synthesized, provenance-grounded context document and
/// the number of recalled drawers it was grounded on.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundedOutput {
    pub context: ContextDocument,
    pub drawer_count: usize,
    /// Drawer IDs of the ranked, capped, provenance-gated pool that fed the
    /// synthesis, in rank order. ARIA_MCP_SPEC § 8.7 (Grounded synthesis): the candidate
    /// section renders this pool; the two-lane ranking is a guarantee the
    /// presentation layer must not re-derive.
    pub ranked_ids: Vec<String>,
}
