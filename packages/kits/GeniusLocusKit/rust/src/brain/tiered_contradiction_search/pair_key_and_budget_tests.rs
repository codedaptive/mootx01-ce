// codechi:test zit
// Tests of the tiered pair key, endpoint ordering, the `top_k` clamp, the
// per-tier fetch budgets and the tier raw-value round trip.

use super::*;

/// Pins the canonical key format: both ids lowercased, joined by `||`, smaller first.
#[test]
fn tiered_pair_key_case_canonical() {
    assert_eq!(tiered_pair_key("AAAA-1111", "bbbb-2222"), "aaaa-1111||bbbb-2222");
    assert_eq!(tiered_pair_key("bbbb-2222", "AAAA-1111"), "aaaa-1111||bbbb-2222");
    assert_eq!(
        tiered_pair_key("AaAa-1111", "BBBB-2222"),
        tiered_pair_key("aaaa-1111", "bbbb-2222")
    );
    // Ordering is decided AFTER lowercasing: uppercase 'B' < 'a' in
    // raw byte order, but the canonical key still puts a-first.
    assert_eq!(tiered_pair_key("BBBB-2222", "aaaa-1111"), "aaaa-1111||bbbb-2222");
}

#[test]
fn ordered_pair_matches_key_ordering() {
    assert_eq!(
        ordered_pair("BBBB-2222", "aaaa-1111"),
        ("aaaa-1111".to_string(), "BBBB-2222".to_string())
    );
    // Case-insensitive tie: total order falls back to raw compare.
    assert_eq!(ordered_pair("AbC", "aBc"), ("AbC".to_string(), "aBc".to_string()));
}

#[test]
fn top_k_clamps_to_ceiling() {
    assert_eq!(effective_top_k(0), 0);
    assert_eq!(effective_top_k(10), 10);
    assert_eq!(effective_top_k(50), 50);
    assert_eq!(effective_top_k(51), 50);
    assert_eq!(effective_top_k(5000), 50);
}

#[test]
fn fetch_budgets_are_k_2k_3k() {
    assert_eq!(ContradictionTier::TypedProven.fetch_budget(7), 7);
    assert_eq!(ContradictionTier::LexicalStructural.fetch_budget(7), 14);
    assert_eq!(ContradictionTier::LexicalValue.fetch_budget(7), 21);
}

#[test]
fn tier_raw_round_trip() {
    for tier in [
        ContradictionTier::TypedProven,
        ContradictionTier::LexicalStructural,
        ContradictionTier::LexicalValue,
    ] {
        assert_eq!(ContradictionTier::from_raw(tier.raw_value()), Some(tier));
    }
    assert_eq!(ContradictionTier::from_raw(0), None);
    assert_eq!(ContradictionTier::from_raw(4), None);
}
