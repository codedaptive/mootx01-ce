// codechi:test rit
// hydration/audit_bridge_anchor_tests.rs — lattice-anchor bridging in `bridge_audit_event`.
// Lattice-anchor bridging for the diffusion zone (node motion modeling
// §5, Option 3a).
use super::*;
use crate::audit::UnifiedAuditValue;
use substrate_types::audit_event::AuditEvent;
use substrate_types::hlc::HLC;
use substrate_types::lattice_anchor::LatticeAnchor;
use substrate_types::row::RowId;

fn event(verb: &str, before: Option<LatticeAnchor>, after: LatticeAnchor) -> AuditEvent {
    AuditEvent {
        event_id: 1,
        estate_uuid: 1,
        row_id: RowId(1),
        hlc: HLC { physical_time: 100, logical_count: 0, node_id: 1 },
        verb: verb.to_string(),
        before_bitmaps: if verb == "capture" { None } else { Some((0, 0, 0)) },
        after_bitmaps: (0, 0, 0),
        before_lattice_anchor: before,
        after_lattice_anchor: after,
        actor: "capture".to_string(),
        reason: None,
    }
}

fn code(s: &str) -> i64 {
    LatticeAnchor::udc(s).udc_code as i64
}

#[test]
fn capture_emits_anchor() {
    let entries = bridge_audit_event(&event("capture", None, LatticeAnchor::udc("530")));
    let anchors: Vec<_> = entries.iter().filter(|e| e.field_path == "latticeAnchor").collect();
    assert_eq!(anchors.len(), 1);
    assert_eq!(anchors[0].before_value, UnifiedAuditValue::Null);
    assert_eq!(anchors[0].after_value, UnifiedAuditValue::Integer(code("530")));
}

#[test]
fn reanchor_emits_before_after() {
    let entries = bridge_audit_event(&event(
        "reanchor",
        Some(LatticeAnchor::udc("530")),
        LatticeAnchor::udc("004"),
    ));
    let anchors: Vec<_> = entries.iter().filter(|e| e.field_path == "latticeAnchor").collect();
    assert_eq!(anchors.len(), 1);
    assert_eq!(anchors[0].before_value, UnifiedAuditValue::Integer(code("530")));
    assert_eq!(anchors[0].after_value, UnifiedAuditValue::Integer(code("004")));
}

#[test]
fn unchanged_anchor_emits_nothing() {
    let entries = bridge_audit_event(&event(
        "mutate",
        Some(LatticeAnchor::udc("530")),
        LatticeAnchor::udc("530"),
    ));
    assert!(entries.iter().all(|e| e.field_path != "latticeAnchor"));
}
