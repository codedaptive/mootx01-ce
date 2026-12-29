// codechi:test rit
use super::fingerprint;
use crate::test_support::community::review::drawer;
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

#[test]
fn fingerprint_sorts_ids_and_honours_filter_and_tombstones() {
    let a = drawer("a", 0, "a", "a", Normal, false);
    let b = drawer("b", 0, "b", "b", Normal, false);
    let c = drawer("c", 0, "c", "c", Normal, false);
    let mut dead = drawer("dead", 0, "dead", "dead", Normal, false);
    dead.tombstoned_at = Some(1);
    assert_eq!(fingerprint(&[b, c, dead, a], |d| d.id != "c"),
        "sha256:7e18f737311b2dc3b2f269dd78396b03:2");
}
