//! `VEC_VERSION`: the `.vec` sidecar's format version.

/// Format version. LE u16.
///
/// The header carries `live_count` (LE u32) after `count`; it is written
/// on save but read and discarded on load, since stale detection recomputes
/// the live count from the tombstone bitmap.
///
/// The serving-generation stamp follows `live_count`: the `vector_generations`
/// registry (model_id, serving_generation) the array was built under.
/// `VectorStore` accepts a sidecar only when the stamp equals the registry it
/// reads at open AND the live count equals the serving-generation row count.
/// The live count alone cannot tell two generations with equal row counts
/// apart; the stamp prevents serving the previous generation's vectors after a
/// crash between `publish_shadow_generation`'s registry flip and the sidecar
/// rebuild.
///
/// Format 0x0004 changes what the partition index means: model runs in slot
/// order tiling `[0, count)`, where 0x0003 stored one first-to-last span per
/// model (spans of interleaved models overlap, and a scan over a span visits
/// other models' slots). `parse_sidecar` rejects a sidecar at any earlier
/// version, and a 0x0004 sidecar whose index is not the run table of its keys;
/// `load` then starts empty and the store rebuilds the sidecar from the table
/// once, at open. The rebuild is the whole migration: it needs no upgrade step.
pub const VEC_VERSION: u16 = 0x0004;
