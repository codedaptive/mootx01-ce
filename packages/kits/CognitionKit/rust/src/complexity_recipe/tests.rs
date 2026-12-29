// codechi:test rit
use super::*;
use super::run_complexity::distribution;

use super::support::{NOW, capture_in_room, coord_with_estate, unconfirmed, uuid_str};

// CK-CM-1: recipe result equals the direct lens call on the same shaped
// input.
#[test]
fn ck_cm1_matches_direct_lens_call() {
    let (coord, h) = coord_with_estate();
    for _ in 0..2 {
        capture_in_room(&coord, &h, &uuid_str(), "research");
    }
    capture_in_room(&coord, &h, "reading-note", "reading");

    let drawers = coord.recall(&h, unconfirmed(), NOW).unwrap();
    let (counts_a, _) = distribution(&drawers, "room");
    let expected = complexity(&counts_a, None, None);

    let out = run_complexity(&coord, &h, unconfirmed(), "room", None, NOW).unwrap();

    assert_eq!(out.result, expected,
        "run_complexity must equal the direct lens call");
    assert_eq!(out.total_count, drawers.len());
}

// CK-CM-2: mutual information is computed when both fields are supplied.
#[test]
fn ck_cm2_mutual_information_present_with_two_fields() {
    let (coord, h) = coord_with_estate();
    capture_in_room(&coord, &h, "a", "lab");
    capture_in_room(&coord, &h, "b", "office");

    let out = run_complexity(&coord, &h, unconfirmed(), "room", Some("wing"), NOW).unwrap();
    assert!(out.result.entropy_b.is_some(), "entropy_b present for field_b");
    // Both "room" and "wing" map to parent_node_id, and the fixture's rooms
    // differ, so this only asserts that mutual information is present.
    assert!(out.result.mutual_information.is_some());
}

// CK-CM-3: empty estate yields zero entropy (B-8).
#[test]
fn ck_cm3_empty_estate_is_guarded() {
    let (coord, h) = coord_with_estate();
    let out = run_complexity(&coord, &h, unconfirmed(), "room", None, NOW).unwrap();
    assert_eq!(out.result.entropy_a, 0.0);
    assert_eq!(out.total_count, 0);
}
