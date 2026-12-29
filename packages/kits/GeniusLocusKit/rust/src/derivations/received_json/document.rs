//! `Document`: the received document kinds.

/// The received documents, each with its own positions. The last two are the
/// `coverage.reason` bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Document {
    /// A result envelope (`DerivationResult`).
    Envelope,
    /// The `facts-v1` artifact (`Vec<serde_json::Value>`).
    Facts,
    /// The `canonical-facts-v1` artifact (`ReceivedCanonicalFacts`).
    CanonicalFacts,
    /// The `fdc-score.v2` artifact (`LatticeScoreResult`).
    LatticeScore,
    /// The `qualified-routing-v3:` reason body.
    RoutingSelections,
    /// The `template-selection-v1:` reason body.
    TemplateSelection,
}
