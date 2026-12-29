import Foundation
import LocusKit
import SubstrateML

// MARK: - Pure core

/// The pure half of the tiered search: pair-key canonicalization,
/// lane ranking, fetch caps, and the synthesis assembler. Estate reads
/// happen in the verb; everything here is deterministic on its inputs
/// so tests drive it without an estate (the `ConflictSweepCore` pattern).
public enum TieredContradictionCore {

    /// Hard ceiling on `topK` — a DoS bound, not a tuning knob. The
    /// lexical lanes over-fetch at 3×topK, so this cap bounds a single
    /// search at 150 screened findings per lane no matter what the
    /// caller (ultimately the MCP layer) asks for. Input validation is
    /// the MCP layer's job; the engine guards anyway.
    public static let topKCeiling = 50

    /// Clamp a requested `topK` to the engine's bounds. Non-positive
    /// requests yield 0 — the verb answers them with a deterministic
    /// empty report rather than trapping or guessing a default.
    public static func effectiveTopK(_ requested: Int) -> Int {
        requested <= 0 ? 0 : min(requested, topKCeiling)
    }

    /// Per-tier fetch budget: tier 1 fetches exactly topK (its lane is
    /// the promotion target and never loses findings to dedup); tiers
    /// 2 and 3 over-fetch at 2× and 3× so synthesis can backfill what
    /// promotion removes. Deeper tiers over-fetch more because they
    /// sit below MORE promotion sources (tier 3 loses pairs to both
    /// tier 1 and tier 2; tier 2 only to tier 1).
    public static func fetchBudget(for tier: ContradictionTier, topK: Int) -> Int {
        topK * tier.rawValue
    }
}
