/// Fast Recall tier — controls which vague-tier items a recall request sees.
/// The fourth `insert_defaults` axis (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2).
///
/// The default (injected automatically when no tier filter is present) is
/// `CurrentAndVague`, which includes both ordinary drawers and vague items
/// but excludes constituents that have been absorbed into a vague item
/// (`represented_by_vague = 1`, bit 21 set).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallTier {
    /// Include ordinary drawers and vague items; exclude absorbed constituents
    /// (`represented_by_vague = 1`). Default tier. Predicate:
    /// `(operational_bitmap & 0x200000) == 0`.
    CurrentAndVague,
    /// Include all drawers regardless of vague-tier status. No bitmap gate.
    All,
    /// Only vague items: `is_vague = 1` (bit 20 set).
    VagueOnly,
    /// Only ordinary episodic drawers: bit 20 = 0 AND bit 21 = 0.
    CurrentOnly,
}
