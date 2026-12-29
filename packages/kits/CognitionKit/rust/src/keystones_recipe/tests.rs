// codechi:test rit
use super::*;

use super::support::{WING, add_edge, coord_with_parent};

// CK-KS-1: end to end over a real estate, a star graph's hub surfaces as the
// top keystone.
#[test]
fn ck_ks1_star_hub_is_the_keystone() {
    let (coord, h) = coord_with_parent();
    add_edge(&coord, &h, "t1", "hub", "s1");
    add_edge(&coord, &h, "t2", "hub", "s2");
    add_edge(&coord, &h, "t3", "hub", "s3");
    add_edge(&coord, &h, "t4", "hub", "s4");

    // ts sentinel: telemetry timestamp is irrelevant to this assertion.
    let top = run_keystones(&coord, &h, WING, 3, 0.0).expect("keystones");
    assert!(!top.is_empty());
    assert_eq!(top[0].id, "hub", "the hub is the load-bearing memory");
    assert!(top.len() <= 3, "top_k bounds the result");
}

// CK-KS-2: a wing with no tunnels yields an empty result.
#[test]
fn ck_ks2_empty_wing_has_no_keystones() {
    let (coord, h) = coord_with_parent();
    // ts sentinel: telemetry timestamp is irrelevant to this assertion.
    let top = run_keystones(&coord, &h, WING, 5, 0.0).expect("keystones");
    assert!(top.is_empty());
}
