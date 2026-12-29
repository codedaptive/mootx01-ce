//! `DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB`: the probe cap for `moot_dream`'s
//! `associates: "all"` mode, an alias of the canonical constant this file defines.

/// Maximum probe count for `moot_dream` when `associates: "all"` is requested.
///
/// "all" mode is intended for post-import full-estate coverage: the caller
/// wants proximity associations mined across every item. Without a cap,
/// `probe_limit: None` passes `usize::MAX` to `recent_item_ids`, loading the
/// whole table and running O(N × k) kNN probes — on a large estate that runs
/// for minutes inside an MCP call.
///
/// 10_000 items is the bound:
///   - At HNSW scale (k = 5, O(k·log N)): ~700K similarity ops, a few seconds.
///   - Personal estates with >10K vector-indexed drawers are exceptional;
///     repeated calls converge anyway (existing associations are skipped).
///   - Consistent with hunt_contradictions' 500-probe per-call bound:
///     the associate sweep is the "full-coverage" companion, so 20× is generous.
///
/// Parity constant: Swift `AriaV2Dream.GeniusLocusLower.allModeMaxProbe = 10_000`
/// (`Sources/AriaMCP/AriaV2Dream+GeniusLocusLower.swift`).
const DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE: usize = 10_000;
/// Exported alias for use in the v2 lower engine (`v2::dream`).  The alias
/// keeps the canonical definition in one place.
pub(crate) const DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB: usize = DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE;
