// matrix/matrix/matrix_tier/decayed_co_occurrence.rs — the decayed O
// projection (§8.13), recomputed in full from the log.
use std::collections::HashMap;
use substrate_types::hlc::HLC;

use crate::audit::{AuditTier, EntryUUID, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
use crate::matrix::{MatrixCoOccurKey, MatrixTier, MatrixValueCoord};

impl MatrixTier {
    /// Compute the DECAYED O projection (§8.13): replay the same
    /// capture/expunge bundles `rebuild` applies, weighting each bundle's
    /// pair contributions by sign × exp(−age·ln2/τ_O) at `now_ms`, τ_O =
    /// §6.8 co-activation (60d). Age keys off the bundle's capture HLC —
    /// the same clock `rebuild` keys O on. FULL recompute by design (see
    /// the field's fp non-associativity note). Deterministic given
    /// (log, now_ms).
    pub fn decayed_co_occurrence(
        log: &UnifiedAuditLog,
        now_ms: i64,
    ) -> HashMap<MatrixCoOccurKey, f64> {
        
        #[derive(Hash, PartialEq, Eq, Clone)]
        struct RowKey {
            tier: AuditTier,
            row_id: EntryUUID,
            hlc: HLC,
        }
        let mut bundle: HashMap<RowKey, Vec<(String, u64)>> = HashMap::new();
        let mut value_bundle: HashMap<RowKey, Vec<MatrixValueCoord>> = HashMap::new();
        let mut bundle_sign: HashMap<RowKey, f64> = HashMap::new();
        for entry in log.ordered_entries() {
            match entry.verb {
                UnifiedAuditVerb::Capture | UnifiedAuditVerb::Expunge => {
                    let key = RowKey {
                        tier: entry.tier,
                        row_id: entry.row_id,
                        hlc: entry.hlc,
                    };
                    match &entry.after_value {
                        UnifiedAuditValue::Bitmap(v) => {
                            bundle.entry(key.clone()).or_default().push((entry.field_path.clone(), *v));
                        }
                        other => {
                            value_bundle.entry(key.clone()).or_default().push(
                                MatrixValueCoord::new(entry.field_path.clone(), other.clone()));
                        }
                    }
                    bundle_sign.insert(key, if entry.verb == UnifiedAuditVerb::Capture { 1.0 } else { -1.0 });
                }
                _ => continue,
            }
        }
        let tau = substrate_ml::decay::half_lives::CO_ACTIVATION_SECONDS;
        let mut projection: HashMap<MatrixCoOccurKey, f64> = HashMap::new();
        for (key, sign) in &bundle_sign {
            // The (field, value) coordinates one bundle contributes — one
            // coordinate per bitmap field carrying its bitmap value (the
            // cookbook's O is field-value, not field-bit) plus the
            // non-bitmap fields directly.
            let mut coords: Vec<MatrixValueCoord> =
                value_bundle.get(key).cloned().unwrap_or_default();
            if let Some(bits) = bundle.get(key) {
                for (path, bitmap) in bits {
                    if *bitmap != 0 {
                        coords.push(MatrixValueCoord::new(
                            path.clone(),
                            UnifiedAuditValue::Bitmap(*bitmap)));
                    }
                }
            }
            if coords.len() < 2 {
                continue;
            }
            // Age computed in f64, not i64: peer-supplied audit HLCs are
            // content-hashed but not range-bounded, and an extreme
            // physical_time (e.g. i64::MIN) would overflow the integer
            // subtraction (debug panic / release wrap). Float math cannot
            // overflow; .max(0.0) clamps future-dated entries.
            let age_seconds = ((now_ms as f64 - key.hlc.physical_time as f64) / 1000.0).max(0.0);
            let weight = sign * (-age_seconds * std::f64::consts::LN_2 / tau).exp();
            for i in 0..coords.len() - 1 {
                for j in (i + 1)..coords.len() {
                    *projection
                        .entry(MatrixCoOccurKey::new(coords[i].clone(), coords[j].clone()))
                        .or_insert(0.0) += weight;
                }
            }
        }
        // Expunge can drive a cell slightly negative in fp; keep only
        // positive cells (decay only forgets).
        projection.retain(|_, v| *v > 0.0);
        projection
    }
}
