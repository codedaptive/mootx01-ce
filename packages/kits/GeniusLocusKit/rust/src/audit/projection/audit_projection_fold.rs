// audit/projection/audit_projection_fold.rs — the last-writer-wins fold of
// the log into a projection, current or as of an HLC.

use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

use super::super::log::{UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditVerb};
use super::{UnifiedProjection, UnifiedProjectionKey, UnifiedRowProjection};

pub struct AuditProjectionFold;

impl AuditProjectionFold {
    pub fn project(log: &UnifiedAuditLog) -> UnifiedProjection {
        Self::fold_ordered(log.ordered_entries())
    }

    pub fn project_as_of(log: &UnifiedAuditLog, cutoff: HLC) -> UnifiedProjection {
        Self::fold_ordered(log.entries_as_of(cutoff))
    }

    fn fold_ordered(entries: Vec<UnifiedAuditEntry>) -> UnifiedProjection {
        let mut rows: BTreeMap<UnifiedProjectionKey, UnifiedRowProjection> = BTreeMap::new();
        for entry in entries {
            let key = UnifiedProjectionKey {
                tier: entry.tier,
                row_id: entry.row_id,
            };
            let state = rows
                .entry(key)
                .or_insert_with(|| UnifiedRowProjection::fresh(entry.tier, entry.row_id));
            // Last-writer-wins per field-path; HLC order makes this
            // deterministic across replicas (cookbook §5.3).
            state
                .fields
                .insert(entry.field_path.clone(), entry.after_value.clone());
            state.last_hlc = entry.hlc;
            state.last_verb = entry.verb;
            match entry.verb {
                UnifiedAuditVerb::Withdraw => state.withdrawn = true,
                UnifiedAuditVerb::Expunge => state.expunged = true,
                UnifiedAuditVerb::Capture if !state.expunged => {
                    // Re-capture after expunge would be a new instance
                    // with a new UUID in the substrate; if this row has
                    // already been expunged, the projection leaves the
                    // tombstone flag in place.
                    state.withdrawn = false;
                }
                _ => {}
            }
        }
        UnifiedProjection { rows }
    }
}
