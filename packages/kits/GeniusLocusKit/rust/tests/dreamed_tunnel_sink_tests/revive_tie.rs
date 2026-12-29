// codechi:test rit
//! Twin of Swift `DreamedTunnelReviveTieTests`.

use genius_locus_kit::DreamedTunnelOutcome;
use uuid::Uuid;

use super::support::{ID_A, ID_B, NOW, drawer, gated, open, pair, retire, seed, snapshot, sorted_ids};

// Among retired dreamed tunnels the earliest filed_at is revived, and on a
// filed_at tie the smallest id, whatever the insert order or direction.
#[test]
fn retired_tie_revives_earliest_filed_then_smallest_id() {
    // (a) Same filed_at, larger id inserted first and in the reversed direction.
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    seed(&coordinator, &handle, &b, &a, ID_B, NOW - 1_000, true);
    seed(&coordinator, &handle, &a, &b, ID_A, NOW - 1_000, true);
    retire(&coordinator, &handle, ID_B);
    retire(&coordinator, &handle, ID_A);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::Revived { tunnel_id: ID_A.to_string() }]);
    assert!(!snapshot(&coordinator, &handle, ID_A).is_retired());
    assert!(snapshot(&coordinator, &handle, ID_B).is_retired());
    assert_eq!(sorted_ids(pair(&coordinator, &handle, &a, &b)), vec![ID_A.to_string(), ID_B.to_string()]);

    // (b) The larger id was filed earlier: filed_at decides before id.
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    seed(&coordinator, &handle, &a, &b, ID_A, NOW - 1_000, true);
    seed(&coordinator, &handle, &a, &b, ID_B, NOW - 2_000, true);
    retire(&coordinator, &handle, ID_A);
    retire(&coordinator, &handle, ID_B);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::Revived { tunnel_id: ID_B.to_string() }]);
    assert!(!snapshot(&coordinator, &handle, ID_B).is_retired());
    assert!(snapshot(&coordinator, &handle, ID_A).is_retired());
    assert_eq!(sorted_ids(pair(&coordinator, &handle, &a, &b)), vec![ID_A.to_string(), ID_B.to_string()]);
}
