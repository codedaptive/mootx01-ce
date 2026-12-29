// hydration/bridge_audit_event.rs — bridges one substrate audit event into its `.locus` tier
// unified entries.

use crate::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditValue};
use super::synthetic_entry_from_substrate_event::synthetic_entry_from_substrate_event;
use super::verb_from_str::verb_from_str;
use super::is_synthetic_verb;
/// Convert one `substrate_types::AuditEvent` into the `UnifiedAuditEntry`
/// items it represents for the `.locus` tier.
///
/// One entry is emitted per bitmap column that changed. Three columns per
/// event: adjective, operational, provenance.
///
/// Field mapping:
///   - tier:        `AuditTier::Locus`
///   - hlc:         the event's HLC, verbatim
///   - verb:        mapped from `event.verb` (string) to `UnifiedAuditVerb`
///   - row_id:      `event.row_id.0` as a 16-byte array (`EntryUUID`)
///   - field_path:  `"adjective"` / `"operational"` / `"provenance"`
///   - before_value: `.bitmap(before_col)` or `.null` on capture
///   - after_value:  `.bitmap(after_col)`
///   - origin_row_id: None
///
/// Synthetic (grant-lifecycle / sensitivity-unlock) verbs are routed to
/// `synthetic_entry_from_substrate_event` instead; they have no bitmap
/// columns to diff.
pub fn bridge_audit_event(event: &substrate_types::audit_event::AuditEvent) -> Vec<UnifiedAuditEntry> {
    let unified_verb = verb_from_str(&event.verb);
    if is_synthetic_verb(unified_verb) {
        return vec![synthetic_entry_from_substrate_event(event, unified_verb)];
    }
    let (after_adj, after_op, after_prov) = event.after_bitmaps;
    let before = event.before_bitmaps;

    let row_uuid: u128 = event.row_id.0;
    let row_bytes = row_uuid.to_be_bytes();
    let entry_uuid = EntryUUID(row_bytes);

    let columns: [(&str, i64, Option<i64>); 3] = [
        ("adjective",   after_adj,  before.map(|(a, _, _)| a)),
        ("operational", after_op,   before.map(|(_, o, _)| o)),
        ("provenance",  after_prov, before.map(|(_, _, p)| p)),
    ];

    let mut entries = Vec::new();
    for (name, after_val, before_val_opt) in columns {
        // Mutator path: skip columns that did not change.
        if let Some(bv) = before_val_opt {
            if bv == after_val {
                continue;
            }
        }
        let before_value = match before_val_opt {
            Some(bv) => UnifiedAuditValue::Bitmap(bv as u64),
            None => UnifiedAuditValue::Null, // capture — no prior state
        };
        let after_value = UnifiedAuditValue::Bitmap(after_val as u64);
        entries.push(UnifiedAuditEntry::new(
            AuditTier::Locus,
            event.hlc,
            unified_verb,
            entry_uuid,
            name.to_string(),
            before_value,
            after_value,
            None,
        ));
    }

    // Lattice anchor (the FDC zone) -> the diffusion zone / topic-trajectory
    // motion model (node motion modeling, Option 3a). The anchor is already on
    // the event (before/after); bridging it through gives the UnifiedAuditLog
    // the zone time-series with no substrate change. Emit on capture (no prior
    // anchor) and whenever a reanchor changes it; a mutate that leaves the
    // anchor unchanged emits nothing here. value = Integer of the u64 UDC code
    // (bit-preserving).
    let after_anchor = event.after_lattice_anchor.udc_code;
    let before_anchor = event.before_lattice_anchor.map(|a| a.udc_code);
    if before_anchor != Some(after_anchor) {
        let before_value = match before_anchor {
            Some(bc) => UnifiedAuditValue::Integer(bc as i64),
            None => UnifiedAuditValue::Null,
        };
        entries.push(UnifiedAuditEntry::new(
            AuditTier::Locus,
            event.hlc,
            unified_verb,
            entry_uuid,
            "latticeAnchor".to_string(),
            before_value,
            UnifiedAuditValue::Integer(after_anchor as i64),
            None,
        ));
    }

    // Q-ID pointer → its own O/T coordinate. The UDC code alone collapses to a
    // uniform class ("Knowledge") for most prose, so co-occurrence and temporal
    // causality gain no per-content structure from it. The Q-ID is the varied
    // per-content concept the FDC classifier resolved, so emit it as a distinct
    // coordinate. Gated on a non-null Q-ID (pointer != 0) so content without a
    // resolved concept adds no uniform-zero coordinate.
    let after_qid = event.after_lattice_anchor.qid_pointer;
    let before_qid = event.before_lattice_anchor.map(|a| a.qid_pointer);
    if before_qid != Some(after_qid) && (after_qid != 0 || before_qid.unwrap_or(0) != 0) {
        let before_value = match before_qid {
            Some(bq) if bq != 0 => UnifiedAuditValue::Integer(bq as i64),
            _ => UnifiedAuditValue::Null,
        };
        let after_value = if after_qid != 0 {
            UnifiedAuditValue::Integer(after_qid as i64)
        } else {
            UnifiedAuditValue::Null
        };
        entries.push(UnifiedAuditEntry::new(
            AuditTier::Locus,
            event.hlc,
            unified_verb,
            entry_uuid,
            "wikidataQID".to_string(),
            before_value,
            after_value,
            None,
        ));
    }
    entries
}
