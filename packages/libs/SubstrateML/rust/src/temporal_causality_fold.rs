// temporal_causality_fold.rs
//
// Temporal causality fold — cookbook §6.4 algorithm implementation.
// Conformance-gated against the test vectors at
// docs/engineering/substrate_reference/test-harness/vectors/temporal_causality_fold.json.
//
// The fold has no cadence of its own. The GeniusLocusKit caller,
// TemporalCausalitySignal, runs it on its `defaultCadenceSeconds` (3600 s,
// hourly by default; packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/Signals/TemporalCausalitySignal.swift).
// The default is a value on that signal, not a guarantee of this fold.
//
// Types: TemporalFieldCoord, TemporalAuditEntry,
// TemporalCausalityKey, TemporalCausalityFold. The caller maps
// GeniusLocusKit UnifiedAuditEntry → TemporalAuditEntry on input and
// TemporalCausalityKey → MatrixTemporalKey on output.
//
// Algorithm contracts (bit-for-bit on the canonical
// test vectors, seed 0xCAFEBABEDEADBEEF):
//
//   1. entries must be pre-sorted ascending by HLC (physical_time,
//      logical_count, node_id). The fold does not re-sort.
//   2. Only entries with HLC > start_watermark are "new" and generate
//      deltas. Entries at or before start_watermark within window_minutes
//      serve as sources for pair-matching.
//   3. lagBucket(deltaMinutes) → smallest boundary in
//      {1,2,4,8,16,32,64,128} >= deltaMinutes; clamped to 128 above.
//   4. 0-ms delta rounds to deltaMin = max(1, 0) = 1; maps to bucket 1.
//   5. deltaMap aggregates per-key; output in stable insertion order.
//
// This root is over 150 lines only because of its inline tests.

mod default_window_minutes;
mod fold;
mod fold_result;
mod fold_with_decay;
mod lag_bucket;
mod lag_buckets;
mod max_window_occupancy;
mod temporal_audit_entry;
mod temporal_audit_entry_impl;
mod temporal_causality_fold_impl;
mod temporal_causality_key;
mod temporal_causality_key_impl;
mod temporal_field_coord;
mod temporal_field_coord_impl;

pub use default_window_minutes::DEFAULT_WINDOW_MINUTES;
pub use fold::fold;
pub use fold_result::FoldResult;
pub use fold_with_decay::fold_with_decay;
pub use lag_bucket::lag_bucket;
pub use lag_buckets::LAG_BUCKETS;
pub use max_window_occupancy::MAX_WINDOW_OCCUPANCY;
pub use temporal_audit_entry::TemporalAuditEntry;
pub use temporal_causality_key::TemporalCausalityKey;
pub use temporal_field_coord::TemporalFieldCoord;

// ---------------------------------------------------------------------------
// Convenience wrapper
// ---------------------------------------------------------------------------

/// Namespace wrapper.
pub struct TemporalCausalityFold;

#[cfg(test)]
use substrate_types::HLC;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(physical_ms: i64) -> HLC {
        HLC { physical_time: physical_ms, logical_count: 0, node_id: 0 }
    }

    fn coord(field: &str, value: &str) -> TemporalFieldCoord {
        TemporalFieldCoord::new(field, value)
    }

    fn entry(ms: i64, coords: Vec<TemporalFieldCoord>) -> TemporalAuditEntry {
        TemporalAuditEntry::new(hlc(ms), coords)
    }

    #[test]
    fn watermark_advances() {
        let entries = vec![entry(0, vec![coord("a", "bitmap:1")]),
                           entry(60_000, vec![coord("b", "bitmap:2")]),
                           entry(120_000, vec![coord("c", "bitmap:3")])];
        let result = fold(&entries, 256, HLC::ZERO);
        assert_eq!(result.new_watermark, hlc(120_000));
    }

    #[test]
    fn determinism() {
        let entries = vec![entry(0, vec![coord("f1", "bitmap:1"), coord("f2", "string:x")]),
                           entry(120_000, vec![coord("g1", "bitmap:5")]),
                           entry(240_000, vec![coord("h1", "integer:99")])];
        let r1 = fold(&entries, 256, HLC::ZERO);
        let r2 = fold(&entries, 256, HLC::ZERO);
        assert_eq!(r1.new_watermark, r2.new_watermark);
        assert_eq!(r1.deltas.len(), r2.deltas.len());
        for ((k1, c1), (k2, c2)) in r1.deltas.iter().zip(&r2.deltas) {
            assert_eq!(k1, k2);
            assert_eq!(c1, c2);
        }
    }

    #[test]
    fn cross_product_delta_count() {
        let earlier = entry(0, vec![coord("field-a", "bitmap:1"), coord("field-b", "bitmap:2")]);
        let newer = entry(60_000, vec![coord("field-c", "bitmap:3"), coord("field-d", "bitmap:4")]);
        let result = fold(&[earlier, newer], 256, HLC::ZERO);
        assert_eq!(result.deltas.len(), 4);
        assert!(result.deltas.iter().all(|(_, count)| *count == 1));
    }

    #[test]
    fn empty_entries_returns_no_deltas_and_unchanged_watermark() {
        let wm = hlc(1_000);
        let result = fold(&[], DEFAULT_WINDOW_MINUTES, wm);
        assert!(result.deltas.is_empty());
        assert_eq!(result.new_watermark, wm);
    }

    #[test]
    fn single_entry_produces_no_pairs() {
        let wm = HLC::ZERO;
        let entries = vec![entry(60_000, vec![coord("f", "bitmap:1")])];
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);
        assert!(result.deltas.is_empty());
        assert_eq!(result.new_watermark, hlc(60_000));
    }

    #[test]
    fn two_entries_within_window_produce_one_pair() {
        let wm = HLC::ZERO;
        // 0 ms and 60_000 ms (1 minute apart) — within 256-minute window.
        let entries = vec![
            entry(0, vec![coord("f", "bitmap:1")]),
            entry(60_000, vec![coord("g", "bitmap:2")]),
        ];
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);
        assert_eq!(result.deltas.len(), 1);
        let (key, count) = &result.deltas[0];
        assert_eq!(key.source, coord("f", "bitmap:1"));
        assert_eq!(key.target, coord("g", "bitmap:2"));
        assert_eq!(key.lag_bucket, 1); // 1 minute → bucket 1
        assert_eq!(*count, 1);
        assert_eq!(result.new_watermark, hlc(60_000));
    }

    #[test]
    fn two_entries_outside_window_produce_no_pairs() {
        let wm = HLC::ZERO;
        // 0 ms and (256+1) minutes = 15_360_000+60_000 ms — outside window.
        let outside_ms = (DEFAULT_WINDOW_MINUTES as i64 + 1) * 60_000;
        let entries = vec![
            entry(0, vec![coord("f", "bitmap:1")]),
            entry(outside_ms, vec![coord("g", "bitmap:2")]),
        ];
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);
        assert!(result.deltas.is_empty());
        assert_eq!(result.new_watermark, hlc(outside_ms));
    }

    #[test]
    fn watermark_respected_no_double_counting() {
        // Entry at t=0 is before watermark; entry at t=60_000 is new.
        // Pair should still be generated (t=0 serves as source).
        let wm = hlc(30_000); // watermark between the two entries
        let entries = vec![
            entry(0, vec![coord("f", "bitmap:1")]),     // ≤ watermark → source only
            entry(60_000, vec![coord("g", "bitmap:2")]), // > watermark → new
        ];
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);
        assert_eq!(result.deltas.len(), 1);
        assert_eq!(result.new_watermark, hlc(60_000));
    }

    #[test]
    fn lag_bucket_boundaries_are_correct() {
        assert_eq!(lag_bucket(1), 1);
        assert_eq!(lag_bucket(2), 2);
        assert_eq!(lag_bucket(3), 4);
        assert_eq!(lag_bucket(4), 4);
        assert_eq!(lag_bucket(5), 8);
        assert_eq!(lag_bucket(8), 8);
        assert_eq!(lag_bucket(9), 16);
        assert_eq!(lag_bucket(16), 16);
        assert_eq!(lag_bucket(17), 32);
        assert_eq!(lag_bucket(32), 32);
        assert_eq!(lag_bucket(33), 64);
        assert_eq!(lag_bucket(64), 64);
        assert_eq!(lag_bucket(65), 128);
        assert_eq!(lag_bucket(128), 128);
        assert_eq!(lag_bucket(200), 128); // above 128 → clamp to 128
    }

    #[test]
    fn occupancy_cap_bounds_sources_to_max() {
        // 514 entries, each 1 second apart (all inside the 256-minute window),
        // each carrying one distinct source coord "s"="{i}". The last entry
        // (index 513) must pair against only the MAX_WINDOW_OCCUPANCY (512)
        // most-recent in-window sources — indices 1..=512 — because the cap
        // drops the oldest as the buffer fills. Source 0 is dropped; source 1
        // and source 512 survive. The watermark makes only the last entry new,
        // so the test proves the cap with one pairing pass.
        let n = MAX_WINDOW_OCCUPANCY + 2; // 514
        let wm = hlc(((n - 2) as i64) * 1000);
        let entries: Vec<TemporalAuditEntry> = (0..n)
            .map(|i| entry((i as i64) * 1000, vec![coord("s", &format!("{i}"))]))
            .collect();
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);

        // Collect the distinct source value_reprs that paired with the last
        // target (index 513).
        let last_target = format!("{}", n - 1);
        let sources_for_last: std::collections::HashSet<String> = result
            .deltas
            .iter()
            .filter(|(k, _)| k.target.value_repr == last_target)
            .map(|(k, _)| k.source.value_repr.clone())
            .collect();

        assert_eq!(
            sources_for_last.len(),
            MAX_WINDOW_OCCUPANCY,
            "last target must pair against exactly the cap-many most-recent sources"
        );
        assert!(
            !sources_for_last.contains("0"),
            "oldest source (0) must be dropped by the occupancy cap"
        );
        assert!(
            sources_for_last.contains("1"),
            "source 1 is the oldest surviving source"
        );
        assert!(
            sources_for_last.contains(&format!("{}", MAX_WINDOW_OCCUPANCY)),
            "source 512 (most-recent before target) must survive"
        );
    }

    #[test]
    fn bucket_at_exactly_128_minutes() {
        let wm = HLC::ZERO;
        let ms_128 = 128i64 * 60_000;
        let entries = vec![
            entry(0, vec![coord("f", "bitmap:1")]),
            entry(ms_128, vec![coord("g", "bitmap:2")]),
        ];
        let result = fold(&entries, DEFAULT_WINDOW_MINUTES, wm);
        assert_eq!(result.deltas.len(), 1);
        assert_eq!(result.deltas[0].0.lag_bucket, 128);
    }
}

#[cfg(test)]
mod decay_projection_tests {
    use super::*;

    fn coord(path: &str, repr: &str) -> TemporalFieldCoord {
        TemporalFieldCoord { field_path: path.to_string(), value_repr: repr.to_string() }
    }
    fn entry(ms: i64, coords: Vec<TemporalFieldCoord>) -> TemporalAuditEntry {
        TemporalAuditEntry { hlc: HLC { physical_time: ms, logical_count: 0, node_id: 0 }, field_coords: coords }
    }

    #[test]
    fn weighted_delta_exact_half_life() {
        // Age exactly one half-life → weight exp(-ln2) = 0.5.
        let entries = vec![
            entry(0, vec![coord("src", "bitmap:1")]),
            entry(600_000, vec![coord("tgt", "bitmap:2")]),
        ];
        let now_ms: i64 = 600_000 + 30 * 86_400 * 1000;
        let result = fold_with_decay(
            &entries, 256, HLC::ZERO, Some(now_ms),
            crate::decay::half_lives::TEMPORAL_CAUSALITY_SECONDS);
        assert_eq!(result.deltas.len(), 1);
        let w = result.weighted_deltas.get(&result.deltas[0].0).copied().unwrap();
        assert!((w - 0.5).abs() < 1e-12);
    }

    #[test]
    fn no_clock_no_weights() {
        let entries = vec![
            entry(0, vec![coord("src", "bitmap:1")]),
            entry(60_000, vec![coord("tgt", "bitmap:2")]),
        ];
        let result = fold(&entries, 256, HLC::ZERO);
        assert!(result.weighted_deltas.is_empty());
        assert_eq!(result.deltas.len(), 1);
    }
}
