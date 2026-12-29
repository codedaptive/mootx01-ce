// `TierFinding`: one finding in a tiered report.

use super::ContradictionTier;

/// One finding in a tiered report. A tagged union in struct clothing:
/// tiers 2/3 carry the lexical fields (cue_kind, score, snippets) and
/// tier 1 carries the typed-proof fields (rule_id, result_id,
/// coordinate_digest, sensitivity_ceiling_raw); the other side's
/// fields are None. Kept as one flat type so the per-tier sections
/// share a report shape and the assembler stays generic over tiers.
#[derive(Debug, Clone, PartialEq)]
pub struct TierFinding {
    pub tier: ContradictionTier,
    /// Case-canonical unordered drawer-pair key (`tiered_pair_key`) —
    /// the assembler's dedup identity across tiers AND ports.
    pub pair_key: String,
    /// Endpoint drawer ids in canonical order (case-insensitively
    /// smaller first, matching `pair_key`'s ordering). Original casing
    /// is preserved — these must round-trip to storage lookups.
    pub drawer_a: String,
    pub drawer_b: String,
    /// Tiers 2/3: `ConflictCueKind` wire string. Tier 1: None (a typed
    /// proof has a rule, not a cue).
    pub cue_kind: Option<String>,
    /// Tier 1: the typed rule that proved the pair. Tiers 2/3: None.
    pub rule_id: Option<String>,
    /// Tier 1: the typed proof rule version. This stays separate from the
    /// result identity because the decline matrix renews on rule versions.
    pub rule_version: Option<String>,
    /// Tiers 2/3: the cue score. Tier 1: None — a typed proof has NO
    /// score; its lane ranks by endpoint recency, and the absence of a
    /// score is load-bearing (nothing may fold tiers into one ranked
    /// list by comparing across this field).
    pub score: Option<f32>,
    /// Tiers 2/3: endpoint content snippets, capped at
    /// `HUNT_SNIPPET_LIMIT` — the same bound the hunter's borderline
    /// feed carries. Ordered to match drawer_a/drawer_b. Tier 1: None
    /// (typed findings never carry content).
    pub source_snippet: Option<String>,
    pub target_snippet: Option<String>,
    /// Tier 1: pair-order-invariant stable result identity from the
    /// sweep's `ConflictOutcome`. Tiers 2/3: None.
    pub result_id: Option<String>,
    /// Tier 1: the coordinate digest for redacted rendering. Tiers
    /// 2/3: None.
    pub coordinate_digest: Option<String>,
    /// Tier 1: the sweep's per-finding sensitivity ceiling, carried
    /// through UNCHANGED (raw adjective-sensitivity value, fail-closed
    /// to Secret upstream when unresolvable — see `run_sweep`'s
    /// ceiling closure). Tiers 2/3: None — their endpoints already
    /// passed the hunter's hardcoded Elevated ceiling before
    /// screening.
    pub sensitivity_ceiling_raw: Option<i64>,
}
