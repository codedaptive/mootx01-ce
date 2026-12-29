// codechi:test zit
//! The supersession cascade: predecessor state flip and the filed tunnel.
use super::*;

// -----------------------------------------------------------------
// Supersession cascade
// -----------------------------------------------------------------

#[test]
fn supersession_cascade_flips_predecessor_state_and_files_tunnel() {
    let store = open_store();
    let lineage = Uuid::new_v4();
    let mut prior = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "v1");
    prior.lineage_id = lineage;
    prior.filed_at = NOW;
    let mut next = sample_drawer("22222222-2222-4222-8222-222222222222", "w", "k", "v2");
    next.lineage_id = lineage;
    next.filed_at = NOW + 100;

    store.add_drawer(&prior, NOW).unwrap();
    store.add_drawer(&next, NOW + 100).unwrap();

    // Predecessor 6-bit state field set to Superseded (raw 16).
    let p_back = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(
        p_back.adjective_bitmap & 0x3F,
        State::Superseded.raw_value()
    );

    // The flip went through the gate → one audit event for the
    // predecessor with after-state superseded (bitmap_audit retired).
    let prow = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let events = store.storage().audit_log().events_for_row(prow).unwrap();
    assert_eq!(events.len(), 2); // predecessor's capture + the supersede flip
    assert_eq!(events[0].verb, "capture");
    assert_eq!(
        events[1].after_adjective & 0x3F,
        State::Superseded.raw_value()
    );

    // Directional supersedes tunnel exists from new → prior.
    let tunnel = store
        .get_tunnel(&format!(
            "supersedes:{}:{}",
            "22222222-2222-4222-8222-222222222222", "11111111-1111-4111-8111-111111111111"
        ))
        .unwrap()
        .unwrap();
    assert_eq!(tunnel.kind, TunnelKind::Supersedes);
    assert_eq!(
        tunnel.source_drawer_id.as_deref(),
        Some("22222222-2222-4222-8222-222222222222")
    );
    assert_eq!(
        tunnel.target_drawer_id.as_deref(),
        Some("11111111-1111-4111-8111-111111111111")
    );
}

/// Success-path consistency of the atomic cascade: successor/genesis,
/// directed tunnel, and predecessor flip/audit share one source transaction.
/// This test checks the committed rows, not rollback under an injected fault.
#[test]
fn cascade_ordering_drawer_tunnel_and_predecessor_flip_all_consistent() {
    let store = open_store();
    let lineage = Uuid::new_v4();
    let mut prior = sample_drawer("aaaa1111-0000-4000-8000-000000000001", "w", "k", "v1");
    prior.lineage_id = lineage;
    prior.filed_at = NOW;
    let mut next = sample_drawer("aaaa2222-0000-4000-8000-000000000002", "w", "k", "v2");
    next.lineage_id = lineage;
    next.filed_at = NOW + 50;

    store.add_drawer(&prior, NOW).unwrap();
    store.add_drawer(&next, NOW + 50).unwrap();

    // Post-condition 1: new drawer is present.
    let new_row = store
        .get_drawer("aaaa2222-0000-4000-8000-000000000002")
        .unwrap()
        .expect("new drawer must be present");
    assert_eq!(new_row.content, "v2");

    // Post-condition 2: supersedes tunnel was filed (new → prior).
    let tunnel_key = format!(
        "supersedes:{}:{}",
        "aaaa2222-0000-4000-8000-000000000002",
        "aaaa1111-0000-4000-8000-000000000001"
    );
    let tunnel = store
        .get_tunnel(&tunnel_key)
        .unwrap()
        .expect("supersedes tunnel must be filed");
    assert_eq!(tunnel.kind, TunnelKind::Supersedes);

    // Post-condition 3: predecessor state flipped to Superseded — ONLY AFTER
    // the tunnel insert, so the lineage graph is always consistent.
    let prior_row = store
        .get_drawer("aaaa1111-0000-4000-8000-000000000001")
        .unwrap()
        .expect("predecessor must still be present");
    assert_eq!(
        prior_row.adjective_bitmap & 0x3F,
        State::Superseded.raw_value(),
        "predecessor must be Superseded after a successful cascade"
    );
}
