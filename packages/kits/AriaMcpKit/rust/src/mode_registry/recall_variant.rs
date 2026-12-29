//! `RecallVariant`: the Recall mode variants that set the answer default.

/// Variants of the Recall mode that change the answer default on moot_memory_search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallVariant {
    /// answer:auto — server decides whether to synthesize (confidence-gated).
    Auto,
    /// answer:never — dense rows only, no synthesis (fastest).
    Rows,
    /// answer:always — always compose a synthesis block over the result rows.
    Answer,
}
