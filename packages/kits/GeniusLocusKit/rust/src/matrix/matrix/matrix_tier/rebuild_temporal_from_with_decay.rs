// matrix/matrix/matrix_tier/rebuild_temporal_from_with_decay.rs — the T fold
// over the event-time clock, with the optional decayed T projection. Over 150
// lines: the method is one fold that cannot be cut without a logic edit.
use std::collections::HashMap;

use substrate_ml::temporal_causality_fold::{TemporalAuditEntry, TemporalFieldCoord};
use substrate_types::hlc::HLC;

use super::decode_value_repr::decode_value_repr;
use crate::audit::{EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
use crate::matrix::{MatrixTemporalKey, MatrixTier, MatrixValueCoord};

impl MatrixTier {
    /// `rebuild_temporal_from` plus the §8.13 decayed T projection. When
    /// `decay_now_ms` is Some, `temporal_causality_decayed` is populated from
    /// the fold's weighted deltas and `decayed_as_of_ms` is stamped.
    pub fn rebuild_temporal_from_with_decay(
        log: &UnifiedAuditLog,
        start_watermark: HLC,
        event_times: &HashMap<EntryUUID, i64>,
        decay_now_ms: Option<i64>,
    ) -> Self {
        let mut tier = MatrixTier::new();

        // Temporal causality keys off the AUTHORED-IN-WORLD clock (event_time),
        // never the capture HLC: "all temporal-cognition primitives
        // key off eventTime, not filedAt." A bulk historical import stamps every
        // drawer with one capture HLC, so hlc-based lags are all 0 and no pairs
        // form; the real causal structure lives in each drawer's event_time. We
        // substitute event_time (ms) into the entry's physical_time, preserving
        // the real HLC's logical_count/node_id for a deterministic tie-break,
        // then re-sort into event_time order. Empty map (streaming/conformance,
        // event_time == capture_time) -> real HLC -> byte-identical.
        let temporal_clock = |entry: &UnifiedAuditEntry| -> HLC {
            match event_times.get(&entry.row_id) {
                Some(&ev) => HLC {
                    physical_time: ev,
                    logical_count: entry.hlc.logical_count,
                    node_id: entry.hlc.node_id,
                },
                None => entry.hlc,
            }
        };

        // INCREMENTAL PRUNE (launch cost): drop entries that cannot pair with
        // any post-watermark entry inside the fold window. The fold keeps an
        // earlier entry S as a source for a later entry T whenever
        //   (T.clock − S.clock) / 60_000 <= window_minutes (integer division)
        // i.e. the clock delta is at most window_minutes*60_000 + 59_999 ms.
        // Therefore S can legitimately be as early as
        //   watermark.physical_time − window_minutes*60_000 − 59_999
        // which equals watermark − ((window_minutes+1)*60_000 − 1).
        //
        // A cutoff of watermark − window_minutes*60_000 is too strict by up to
        // 59_999 ms: it drops sources the fold keeps and breaks the
        // incremental == full_rebuild invariant.
        //
        // A full rebuild (start_watermark == ZERO) keeps every entry (i64::MIN).
        let temporal_cutoff_ms: i64 = if start_watermark == HLC::ZERO {
            i64::MIN
        } else {
            start_watermark.physical_time
                - ((Self::TEMPORAL_WINDOW_MINUTES as i64 + 1) * 60_000 - 1)
        };
        // Build (original_index, clock, coords); the index is a deterministic
        // secondary sort key so two rows with an identical substituted clock
        // order identically.
        let mut built: Vec<(usize, HLC, Vec<TemporalFieldCoord>)> = log
            .ordered_entries()
            .into_iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                if !matches!(entry.verb, UnifiedAuditVerb::Capture | UnifiedAuditVerb::Expunge) {
                    return None;
                }
                // Exclude the wikidataQID coordinate from T. QID is the
                // high-cardinality per-content concept the FDC classifier
                // resolved; it is meaningful for co-occurrence (O, within-event
                // structure) but as a temporal (T, cross-event) coordinate it
                // pairs every distinct concept with every other, generating a
                // unique source×target key per content pair — noise rather than
                // causal signal, and the dominant term in the T key blow-up on a
                // dense import window. It stays in O (rebuild()); it is dropped
                // here only.
                // See the 512-source temporal-matrix bound.
                if entry.field_path == "wikidataQID" {
                    return None;
                }
                let clock = temporal_clock(&entry);
                if clock.physical_time < temporal_cutoff_ms {
                    return None;
                }
                let field_coords: Vec<TemporalFieldCoord> = match &entry.after_value {
                    UnifiedAuditValue::Bitmap(v) => vec![TemporalFieldCoord::new(
                        entry.field_path.clone(),
                        format!("bitmap:{}", v),
                    )],
                    UnifiedAuditValue::StringValue(s) => vec![TemporalFieldCoord::new(
                        entry.field_path.clone(),
                        format!("string:{}", s),
                    )],
                    UnifiedAuditValue::Integer(v) => vec![TemporalFieldCoord::new(
                        entry.field_path.clone(),
                        format!("integer:{}", v),
                    )],
                    UnifiedAuditValue::Bytes(b) => vec![TemporalFieldCoord::new(
                        entry.field_path.clone(),
                        format!("bytes:{}", b.len()),
                    )],
                    // Null after-value contributes no coordinate; the entry
                    // advances the watermark but generates no T pairs.
                    UnifiedAuditValue::Null => vec![],
                };
                Some((idx, clock, field_coords))
            })
            .collect();
        built.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let temporal_entries: Vec<TemporalAuditEntry> = built
            .into_iter()
            .map(|(_, clock, coords)| TemporalAuditEntry::new(clock, coords))
            .collect();

        // Fold from the supplied watermark: ZERO for a full rebuild (every entry
        // is "new"), or the persisted temporal_watermark_hlc for incremental
        // hydration (only new cross-pairs emitted).
        let result = substrate_ml::temporal_causality_fold::fold_with_decay(
            &temporal_entries,
            Self::TEMPORAL_WINDOW_MINUTES as i32,
            start_watermark,
            decay_now_ms,
            substrate_ml::decay::half_lives::TEMPORAL_CAUSALITY_SECONDS,
        );

        for (fold_key, delta) in result.deltas {
            // Map TemporalCausalityKey → (source, target, delta_minutes) for
            // apply_temporal_event. Pass lag_bucket directly as delta_minutes:
            // apply_temporal_event calls lag_bucket_for_minutes internally
            // and the bucket value maps to itself for every boundary value in
            // {1,2,4,8,16,32,64,128}.
            let src = MatrixValueCoord::new(
                fold_key.source.field_path.clone(),
                decode_value_repr(&fold_key.source.value_repr),
            );
            let tgt = MatrixValueCoord::new(
                fold_key.target.field_path.clone(),
                decode_value_repr(&fold_key.target.value_repr),
            );
            tier.apply_temporal_event(src, tgt, fold_key.lag_bucket as u32, delta);
        }

        tier.temporal_watermark_hlc = result.new_watermark;
        // Map the fold's decayed weights the same way the count loop
        // maps deltas.
        if let Some(now_ms) = decay_now_ms {
            for (fold_key, weight) in &result.weighted_deltas {
                let key = MatrixTemporalKey {
                    source: MatrixValueCoord::new(
                        fold_key.source.field_path.clone(),
                        decode_value_repr(&fold_key.source.value_repr),
                    ),
                    target: MatrixValueCoord::new(
                        fold_key.target.field_path.clone(),
                        decode_value_repr(&fold_key.target.value_repr),
                    ),
                    lag_bucket: fold_key.lag_bucket as u32,
                };
                tier.temporal_causality_decayed.insert(key, *weight);
            }
            tier.decayed_as_of_ms = now_ms;
        }
        tier
    }
}
