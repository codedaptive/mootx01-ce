// codechi:test rit
// udc_prefix_hash strips non-digits and takes the first four.

use crate::drawer_fingerprint::udc_prefix_hash;

#[test]
fn udc_prefix_hash_strips_separators() {
    // "613.71" -> "6137"
    assert_eq!(
        udc_prefix_hash("613.71"),
        substrate_types::fnv::hash16("6137")
    );
}

#[test]
fn udc_prefix_hash_caps_at_four_digits() {
    // "1234567" -> "1234"
    assert_eq!(
        udc_prefix_hash("1234567"),
        substrate_types::fnv::hash16("1234")
    );
}

#[test]
fn udc_prefix_hash_empty_string() {
    assert_eq!(udc_prefix_hash(""), substrate_types::fnv::hash16(""));
}
