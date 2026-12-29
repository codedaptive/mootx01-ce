// distillation/injection_depth.rs
//
// The `InjectionDepth` enum.

/// Controls how much provenance context is injected alongside a factoid in
/// ARIA responses. Thresholds must stay in lockstep across both ports.
///
/// conf >= 0.7  → FactoidOnly          (prose only, high confidence)
/// conf ∈ [0.4, 0.7) → FactoidWithMeta      (prose + distillation metadata)
/// conf < 0.4   → FactoidWithProvenance (prose + metadata + source drawer IDs)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionDepth {
    /// conf >= 0.7: prose only.
    FactoidOnly,
    /// conf ∈ [0.4, 0.7): prose + [distilled from N memories, conf=X].
    FactoidWithMeta,
    /// conf < 0.4: prose + [distilled, conf=X, sources: drawer_id].
    FactoidWithProvenance,
}
