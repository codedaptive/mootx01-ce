// temporal_causality_fold/fold_with_decay.rs
//
// `fold_with_decay`.

use std::collections::HashMap;

use substrate_types::HLC;

use super::{FoldResult, lag_bucket, MAX_WINDOW_OCCUPANCY, TemporalAuditEntry, TemporalCausalityKey};

/// `fold` plus the §6.8 decayed projection: when
/// `decay_now_ms` is Some, `weighted_deltas` accumulates
/// exp(−age·ln2/τ) per pair, age clamped at 0 (future-stamped pairs are
/// treated as "now" — the TypedDecayWeighting convention).
pub fn fold_with_decay(
    entries: &[TemporalAuditEntry],
    window_minutes: i32,
    start_watermark: HLC,
    decay_now_ms: Option<i64>,
    decay_half_life_seconds: f64,
) -> FoldResult {
    // Rolling buffer of earlier entries within window_minutes.
    let mut buffer: Vec<&TemporalAuditEntry> = Vec::new();

    // Aggregated delta map.
    let mut delta_map: HashMap<TemporalCausalityKey, i64> = HashMap::new();
    // Decayed projection accumulator (§6.8); populated only with a decay clock.
    let mut weighted_map: HashMap<TemporalCausalityKey, f64> = HashMap::new();

    // Stable insertion-order tracking.
    let mut key_order: Vec<TemporalCausalityKey> = Vec::new();
    let mut key_index: HashMap<TemporalCausalityKey, usize> = HashMap::new();

    let mut new_watermark = start_watermark;

    for entry in entries {
        // Evict entries too old to pair with this entry.
        buffer.retain(|older| {
            let delta_ms = entry.hlc.physical_time - older.hlc.physical_time;
            let delta_min = (delta_ms / 60_000) as i32;
            delta_min <= window_minutes
        });

        if entry.hlc > start_watermark {
            // New entry — generate deltas against buffer.
            if !entry.field_coords.is_empty() {
                for older in &buffer {
                    if older.field_coords.is_empty() {
                        continue;
                    }
                    let delta_ms = entry.hlc.physical_time - older.hlc.physical_time;
                    // Clamp to 1 minimum (same-ms → 1-minute bucket).
                    let delta_min = std::cmp::max(1, (delta_ms / 60_000) as i32);
                    let bucket = lag_bucket(delta_min);
                    for src in &older.field_coords {
                        for tgt in &entry.field_coords {
                            let key = TemporalCausalityKey::new(
                                src.clone(),
                                tgt.clone(),
                                bucket,
                            );
                            if !key_index.contains_key(&key) {
                                let idx = key_order.len();
                                key_index.insert(key.clone(), idx);
                                key_order.push(key.clone());
                            }
                            if let Some(now_ms) = decay_now_ms {
                                let age_seconds =
                                    ((now_ms - entry.hlc.physical_time) as f64 / 1000.0).max(0.0);
                                *weighted_map.entry(key.clone()).or_insert(0.0) += (-age_seconds
                                    * std::f64::consts::LN_2
                                    / decay_half_life_seconds)
                                    .exp();
                            }
                            *delta_map.entry(key).or_insert(0) += 1;
                        }
                    }
                }
            }
            if entry.hlc > new_watermark {
                new_watermark = entry.hlc;
            }
        }

        buffer.push(entry);

        // Occupancy cap: retain only the MAX_WINDOW_OCCUPANCY most-recent
        // in-window entries as pairing sources. The buffer is ascending by
        // clock, so the oldest sit at the front — drop them. This keeps the
        // per-entry eviction scan and pairing loop bounded regardless of how
        // many events share a window.
        if buffer.len() > MAX_WINDOW_OCCUPANCY {
            let excess = buffer.len() - MAX_WINDOW_OCCUPANCY;
            buffer.drain(0..excess);
        }
    }

    // Reconstruct deltas in stable insertion order, filtering zero counts.
    let deltas: Vec<(TemporalCausalityKey, i64)> = key_order
        .into_iter()
        .filter_map(|key| {
            let count = delta_map.get(&key).copied().unwrap_or(0);
            if count > 0 { Some((key, count)) } else { None }
        })
        .collect();

    FoldResult {
        deltas,
        new_watermark,
        weighted_deltas: weighted_map,
    }
}
