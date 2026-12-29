import Foundation
import SubstrateTypes

// MARK: - RecallTier

/// Fast Recall tier — controls which vague-tier items a recall request sees.
/// The fourth `insertDefaults` axis (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2).
///
/// The default (injected automatically when no tier filter is present) is
/// `.currentAndVague`, which includes both ordinary drawers and vague items
/// but excludes constituents that have been absorbed into a vague item
/// (those carry `representedByVague = true` / bit 21 set).
///
/// Callers explicitly widening to all content (including absorbed constituents)
/// pass `.recallTier(.all)`.
public enum RecallTier: Sendable {
    /// Include ordinary drawers and vague items; exclude absorbed constituents
    /// (`represented_by_vague = 1`). This is the default tier injected by
    /// `insertDefaults` when no tier filter is present. Predicate:
    /// `(operationalBitmap & 0x200000) == 0`.
    case currentAndVague
    /// Include all drawers regardless of vague-tier status. No bitmap gate
    /// applied. Use when the caller explicitly wants absorbed constituents too
    /// (e.g. for direct hydration or debugging).
    case all
    /// Include only drawers where `is_vague = 1` (bit 20 set). Returns only
    /// consolidated vague items. Used by the `vagueRecall` two-hop verb hop-1.
    case vagueOnly
    /// Include only drawers where `is_vague = 0` AND `represented_by_vague = 0`.
    /// Ordinary episodic drawers only — no vague items, no absorbed constituents.
    case currentOnly
}
