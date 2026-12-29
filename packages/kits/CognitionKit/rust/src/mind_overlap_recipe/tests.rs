// codechi:test rit
use super::*;
use genius_locus_kit::EstateCoordinator;

use uuid::Uuid;
use super::support::{NOW, all, capture, open_estate};

// CK-MO-1: two estates with the SAME memories overlap more than an estate
// and one with disjoint memories. The test calls run_mind_overlap, which
// recalls both estates' drawer sets and fingerprints them locally before
// reducing to DP summaries. The final comparison is over summaries only.
#[test]
fn ck_mo1_convergent_overlaps_more_than_divergent() {
    let mut coord = EstateCoordinator::new();
    let a = open_estate(&mut coord, [1; 16]);
    let twin = open_estate(&mut coord, [2; 16]); // same memories as A
    let other = open_estate(&mut coord, [3; 16]); // disjoint memories

    // A and its twin share content, room and lattice anchors (concepts 1xx);
    // "other" is disjoint on all three (concepts 6xx). The fingerprint encodes
    // the lattice block, so the anchors carry the convergence signal. Enough
    // drawers that the aggregate signal dominates the DP noise.
    let phil_udc = ["100", "110", "120", "130", "140", "150"];
    for (i, u) in phil_udc.iter().enumerate() {
        capture(&coord, &a, &format!("philosophy note {i}"), "study", u);
        capture(&coord, &twin, &format!("philosophy note {i}"), "study", u);
    }
    for (i, u) in ["600", "610", "620", "630", "640", "650"]
        .iter()
        .enumerate()
    {
        capture(&coord, &other, &format!("cooking note {i}"), "kitchen", u);
    }

    let conv = run_mind_overlap(&coord, &a, &twin, all, NOW).expect("overlap");
    let div = run_mind_overlap(&coord, &a, &other, all, NOW).expect("overlap");
    assert!(
        conv.overlap > div.overlap,
        "convergent minds overlap more: {} vs {}",
        conv.overlap,
        div.overlap
    );
}

// CK-MO-2: an empty estate yields zero overlap (guarded).
#[test]
fn ck_mo2_empty_guarded() {
    let mut coord = EstateCoordinator::new();
    let a = open_estate(&mut coord, [4; 16]);
    let b = open_estate(&mut coord, [5; 16]);
    capture(&coord, &a, "alpha", "study", "100");
    // b is empty
    let mo = run_mind_overlap(&coord, &a, &b, all, NOW).expect("overlap");
    assert_eq!(mo.overlap, 0.0);
}

// Pins the shared key bytes, with hex letters in both UUIDs, in either
// argument order.
#[test]
fn shared_key_is_the_uppercase_pair_swift_builds() {
    let a = Uuid::parse_str("9f8e7d6c-5b4a-4321-8fed-cba987654321").unwrap();
    let b = Uuid::parse_str("1a2b3c4d-5e6f-4a1b-9c2d-3e4f5a6b7c8d").unwrap();
    let expected = "1A2B3C4D-5E6F-4A1B-9C2D-3E4F5A6B7C8D|9F8E7D6C-5B4A-4321-8FED-CBA987654321";
    assert_eq!(super::shared_key(&a, &b), expected);
    assert_eq!(super::shared_key(&b, &a), expected);
}
