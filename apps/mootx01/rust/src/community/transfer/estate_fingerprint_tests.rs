// codechi:test rit
use super::*;
use std::collections::HashSet;
use uuid::Uuid;

#[test]
fn empty_occupied_set_hashes_empty_string() {
    assert_eq!(estate_fingerprint(&HashSet::new()), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}
#[test]
fn occupied_uuids_are_sorted_lowercase_and_comma_separated() {
    let occupied = HashSet::from([
        Uuid::parse_str("FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF").unwrap(),
        Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
    ]);
    assert_eq!(estate_fingerprint(&occupied), "20ee2864a148031ef14ad1732f7ecebf7e5d06b9d9e71336b0c24629afc119d5");
}
