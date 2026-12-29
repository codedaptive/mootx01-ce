// codechi:test zit
use super::*;

use super::support::{WING, add_edge, coord_with_parent};

// CK-CS-1: two tunnel-cliques in a wing surface as two emergent themes,
// end-to-end over a real estate. The estate finds clusters you never named.
#[test]
fn ck_cs1_two_cliques_two_constellations() {
    let (coord, h) = coord_with_parent();
    // Triangle A.
    add_edge(&coord, &h, "t1", "A1", "A2");
    add_edge(&coord, &h, "t2", "A1", "A3");
    add_edge(&coord, &h, "t3", "A2", "A3");
    // Triangle B.
    add_edge(&coord, &h, "t4", "B1", "B2");
    add_edge(&coord, &h, "t5", "B1", "B3");
    add_edge(&coord, &h, "t6", "B2", "B3");

    // ts sentinel: telemetry timestamp is irrelevant to this assertion.
    let c = run_constellation(&coord, &h, WING, 0.0).expect("constellation");
    assert_eq!(c.communities.len(), 2, "two cliques ⇒ two emergent themes");
}

// CK-CS-2: an empty wing ⇒ no constellations (guarded).
#[test]
fn ck_cs2_empty_wing_guarded() {
    let (coord, h) = coord_with_parent();
    // ts sentinel: telemetry timestamp is irrelevant to this assertion.
    let c = run_constellation(&coord, &h, WING, 0.0).expect("constellation");
    assert!(c.communities.is_empty());
}
