// codechi:test rit
//! Twin of Swift `DreamedTunnelReviveTests`.

use genius_locus_kit::DreamedTunnelOutcome;
use uuid::Uuid;

use super::support::{
    ID_A, ID_C, NOW, RETIRED_BIT, audit_count, drawer, gated, open, pair, retire, seed, snapshot, sorted_ids,
};

// Gate 2: OMEGA retires the dreamed tunnel; a later gated co-recall clears
// the retired bit on the same id through unretire, audited, with no new row.
#[test]
fn retired_dreamed_tunnel_is_revived() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let first = Uuid::new_v4();
    coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, first)], 10, "dreaming-daemon", NOW)
        .expect("create");
    coordinator
        .retire_tunnel(&handle, &pair(&coordinator, &handle, &a, &b)[0].id, "dreaming-daemon", NOW / 1_000)
        .expect("retire");

    // The later co-recall arrives in the other endpoint order with a fresh id.
    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&b, &a, Uuid::new_v4())], 10, "dreaming-daemon", NOW + 60_000)
        .expect("revive");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::Revived { tunnel_id: first.to_string().to_uppercase() }]);
    let tunnels = pair(&coordinator, &handle, &a, &b);
    assert_eq!(tunnels.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), vec![first.to_string().to_uppercase()]);
    assert!(!tunnels[0].is_retired());
    assert!(tunnels[0].is_dreamed());
    let trail = coordinator.estate_for(&handle).expect("estate").audit_trail(&first.to_string().to_uppercase()).expect("trail");
    assert_eq!(trail.iter().map(|e| e.verb.as_str()).collect::<Vec<_>>(), vec!["capture", "mutate"]);
    let revival = trail.last().expect("revival event");
    assert_eq!(revival.reason, None);
    let before = revival.before_bitmaps.expect("before");
    let after = revival.after_bitmaps;
    assert_ne!(before.1 & RETIRED_BIT, 0);
    assert_eq!(after.1 & RETIRED_BIT, 0);
    assert_eq!(before.0, after.0);
    assert_eq!(before.2, after.2);
    assert_eq!(before.1 ^ after.1, RETIRED_BIT);
}

// A declared tunnel outranks a retired dreamed tunnel for the same pair, even
// when the retired one was filed first: nothing is revived or written.
#[test]
fn declared_tunnel_blocks_revival_of_retired_dreamed() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    seed(&coordinator, &handle, &a, &b, ID_A, NOW - 2_000, true);
    retire(&coordinator, &handle, ID_A);
    seed(&coordinator, &handle, &b, &a, ID_C, NOW - 1_000, false);
    let retired_before = snapshot(&coordinator, &handle, ID_A);
    assert!(retired_before.is_retired());
    let audit_before = audit_count(&coordinator, &handle);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::DeclaredTunnelPresent { tunnel_id: ID_C.to_string() }]);
    assert_eq!(snapshot(&coordinator, &handle, ID_A), retired_before);
    assert_eq!(sorted_ids(pair(&coordinator, &handle, &a, &b)), vec![ID_A.to_string(), ID_C.to_string()]);
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
}

// A live dreamed tunnel outranks a retired dreamed tunnel for the same pair,
// even when the retired one was filed first: nothing is revived or written.
#[test]
fn live_dreamed_tunnel_blocks_revival_of_retired_dreamed() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    seed(&coordinator, &handle, &a, &b, ID_A, NOW - 2_000, true);
    retire(&coordinator, &handle, ID_A);
    seed(&coordinator, &handle, &b, &a, ID_C, NOW - 1_000, true);
    let retired_before = snapshot(&coordinator, &handle, ID_A);
    assert!(retired_before.is_retired());
    let audit_before = audit_count(&coordinator, &handle);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::DreamedTunnelPresent { tunnel_id: ID_C.to_string() }]);
    assert_eq!(snapshot(&coordinator, &handle, ID_A), retired_before);
    assert_eq!(sorted_ids(pair(&coordinator, &handle, &a, &b)), vec![ID_A.to_string(), ID_C.to_string()]);
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
}
