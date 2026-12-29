// claimed_lanes.rs: `CLAIMED_LANES`, the vector lanes this engine writes, claims and deletes per slot.

/// The vector lanes this engine writes, claims and deletes per slot: lane 0
/// is the 256-bit engram row every build writes; lane 1 is the whole-record
/// float row. Every claim writer (the indexing registration, drain, backfill
/// and `reconcile_configured_providers`) follows one rule, `desired_claim_keys`:
/// lane 0 for every slot in standalone mode but only the default slot in
/// attached mode, and lane 1 only for a slot that holds it or whose model has
/// no coverage row yet. A float row is written only while its lane-1 key is in
/// that set, so a lane-1 claim released on a populated estate stays released
/// and gains no rows (CORPUSKIT_SPEC I-21).
pub const CLAIMED_LANES: [u32; 2] = [0, 1];
