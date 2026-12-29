// codechi:test rit
use super::support::*;

// --- supersession cascade from a contested predecessor (LOCUSKIT_SPEC § B-2, Implicit) ---

/// Capture `v1` in `lineage` and move it to contested through `mutate_at`.
fn contested_predecessor(estate: &Estate, lineage: Uuid) -> Drawer {
    let v1 = capture_in_lineage(estate, "v1", lineage, 1_700_000_001);
    estate.mutate_at(&v1.id, MutationKind::Contest, None, MUTATE_NOW).unwrap();
    assert_eq!(state_of(estate, &v1.id), State::Contested);
    v1
}

/// The cascade's three effects on a contested predecessor: state is
/// superseded, the successor → predecessor `supersedes` tunnel exists, and
/// the predecessor gained exactly one audit row (the flip).
fn assert_contested_cascade(estate: &Estate, v1: &Drawer, v2: &Drawer, audit_before: usize) {
    assert_eq!(state_of(estate, &v1.id), State::Superseded, "contested predecessor flips to superseded");
    assert_eq!(state_of(estate, &v2.id), State::Active);
    let tunnel = estate
        .get_tunnel(&format!("supersedes:{}:{}", v2.id, v1.id))
        .unwrap()
        .expect("cascade files a supersedes tunnel successor -> predecessor");
    assert_eq!(tunnel.kind, crate::tunnel_operational::TunnelKind::Supersedes);
    assert_eq!(tunnel.source_drawer_id.as_deref(), Some(v2.id.as_str()));
    assert_eq!(tunnel.target_drawer_id.as_deref(), Some(v1.id.as_str()));
    assert_eq!(
        estate.store.audit_events_for_row(&v1.id).unwrap().len(),
        audit_before + 1,
        "the flip appends exactly one audit row on the predecessor"
    );
}

#[test]
fn capture_supersession_cascade_flips_contested_predecessor() {
    // The predecessor lookup (`g_state_cluster < 3`) selects a contested
    // row; before SubstrateLib 2.4.0 the lifecycle table refused
    // contested --supersede--> superseded and this capture failed.
    let estate = make_estate();
    let lineage = Uuid::new_v4();
    let v1 = contested_predecessor(&estate, lineage);
    let audit_before = estate.store.audit_events_for_row(&v1.id).unwrap().len();

    let v2 = capture_in_lineage(&estate, "v2", lineage, 1_700_000_002);

    assert_contested_cascade(&estate, &v1, &v2, audit_before);
}

#[test]
fn capture_batch_supersession_cascade_flips_contested_predecessor() {
    // Same as the single path, through `insert_capture_batch`'s
    // in-transaction cascade; before SubstrateLib 2.4.0 the flip was
    // refused and the whole batch rolled back.
    let estate = make_estate();
    let lineage = Uuid::new_v4();
    let v1 = contested_predecessor(&estate, lineage);
    let audit_before = estate.store.audit_events_for_row(&v1.id).unwrap().len();

    let mut frame = CaptureFrame::new(
        "v2 batched",
        CaptureChannel::Typed,
        "r",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    frame.lineage_id = Some(lineage);
    let v2 = estate.capture_batch(vec![frame], 1_700_000_002).unwrap().remove(0);

    assert_contested_cascade(&estate, &v1, &v2, audit_before);
}
