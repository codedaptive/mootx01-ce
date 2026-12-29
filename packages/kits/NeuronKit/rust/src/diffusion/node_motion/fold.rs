// node_motion/fold.rs
//
// The `fold` function, with its private helper `MS_PER_DAY`.

use genius_locus_kit::audit::log::{EntryUUID, UnifiedAuditEntry, UnifiedAuditValue};
use std::collections::HashSet;

use super::NodeMotion;

const MS_PER_DAY: f64 = 86_400_000.0;

/// Fold a node's HLC-ordered audit entries into its motion model.
/// Deterministic over (entries, now_ms, lambda_per_day).
pub fn fold(
    entries: &[UnifiedAuditEntry],
    row_id: EntryUUID,
    now_ms: i64,
    lambda_per_day: f64,
) -> NodeMotion {
    // The packed-HLC layout truncates physical_time to the low 40 bits of
    // epoch-ms, so align `now` to the same domain (and wrap the diff); otherwise
    // the untruncated wall clock dwarfs the truncated physical and every age reads
    // as millennia, collapsing volatility to 0. ~34-year window — no real wrap.
    const PHYSICAL_MASK: i64 = (1 << 40) - 1;
    let now_ms_masked = now_ms & PHYSICAL_MASK;

    // Dedup key is the FULL HLC identity (physical, logical, node) — not the
    // physical millisecond alone. HLC identity/order is lexicographic over the
    // triple, so two mutations in the same millisecond (bulk import, bursty
    // writes) are distinct HLCs differing only in logical_count and must each
    // contribute one volatility tick / event count. The key uses the RAW
    // (untruncated) physical for identity; the 40-bit mask below is only for the
    // age math.
    let mut seen_hlc: HashSet<(i64, i32, i32)> = HashSet::new();
    let mut volatility = 0.0_f64;
    let mut event_count = 0usize;
    let mut last_ms: Option<i64> = None;
    let mut trajectory: Vec<u64> = Vec::new();

    for entry in entries.iter().filter(|e| e.row_id == row_id) {
        let physical = entry.hlc.physical_time & PHYSICAL_MASK;

        // Distinct mutation moment -> one decay-weighted contribution. One drawer
        // write emits several field entries sharing one HLC.
        if seen_hlc.insert((
            entry.hlc.physical_time,
            entry.hlc.logical_count,
            entry.hlc.node_id,
        )) {
            let mut dt = now_ms_masked - physical;
            if dt < 0 {
                dt += PHYSICAL_MASK + 1; // 40-bit wrap
            }
            let age_days = dt as f64 / MS_PER_DAY;
            volatility += (-lambda_per_day * age_days).exp();
            event_count += 1;
            if last_ms.map_or(true, |l| physical > l) {
                last_ms = Some(physical);
            }
        }

        // Topic trajectory: the anchor codes, in HLC order.
        if entry.field_path == "latticeAnchor" {
            if let UnifiedAuditValue::Integer(coded) = &entry.after_value {
                trajectory.push(*coded as u64);
            }
        }
    }

    NodeMotion {
        row_id,
        volatility,
        event_count,
        last_event_physical_ms: last_ms,
        anchor_trajectory: trajectory,
    }
}
