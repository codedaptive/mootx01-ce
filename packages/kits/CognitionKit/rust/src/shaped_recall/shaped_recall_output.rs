//! The shaped-recall output type.

use genius_locus_kit::signal_read::{SignalReadResult, SignalReadReceipt};

use crate::precise_recall::PreciseMatch;

/// The output of a shaped recall: the ranked matches (the `PreciseMatch` shape
/// shared with `precise_recall`, so the ARIA surface serializes both the same way)
/// and the preset name actually applied.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapedRecallOutput {
    /// Up to `limit` matches, in the fused rank order the shaped recall produced.
    pub matches: Vec<PreciseMatch>,
    /// The preset name that was applied. Echoes the requested preset, or
    /// `"balanced"` when an unknown name degraded to unsteered recall.
    pub applied_preset: String,
    pub selected_signal_result: Option<SignalReadResult>,
    pub read_receipt: Option<SignalReadReceipt>,
}
