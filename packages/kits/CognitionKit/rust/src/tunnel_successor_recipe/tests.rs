// codechi:test zit
use super::*;

use super::support::{WING, coord_with_parent, edge};

// CK-TS-1: from the anchor, the more-frequently-tunneled target is the
// stronger prediction; an unrelated edge elsewhere is ignored.
#[test]
fn ck_ts1_frequent_successor_ranks_first() {
    let (coord, h) = coord_with_parent();
    edge(&coord, &h, "t1", "anchor", "X");
    edge(&coord, &h, "t2", "anchor", "X");
    edge(&coord, &h, "t3", "anchor", "Y");
    edge(&coord, &h, "t4", "other", "Z");

    let out = run_tunnel_successor(&coord, &h, WING, "anchor", 5).expect("anticipate");
    assert_eq!(out.len(), 2, "only the anchor's successors");
    assert_eq!(out[0].id, "X", "the frequent successor leads");
    assert_eq!(out[0].weight, 2);
    assert_eq!(out[1].id, "Y");
}

// CK-TS-2: an anchor with no outgoing tunnels predicts nothing (guarded).
#[test]
fn ck_ts2_no_successors_empty() {
    let (coord, h) = coord_with_parent();
    edge(&coord, &h, "t1", "other", "Z");
    let out = run_tunnel_successor(&coord, &h, WING, "anchor", 5).expect("anticipate");
    assert!(out.is_empty());
}
