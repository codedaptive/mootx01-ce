// codechi:test zut
//! DCP normalizer overflow rejection. Every implementation must give the same
//! nothing/something answer; an input accepted by one and refused by another is a
//! conformance break at exactly the values an attacker picks.
//!
//! The normalizers already return `Option`, so an out-of-range value is
//! reported the same way an unparseable one is: `None`. Rejecting overflow
//! is not a range policy — `i64::MAX` seconds is still accepted, because
//! it does not overflow.
//!
//! RELEASE MODE MATTERS HERE. An unchecked `n * mult` panics in debug builds
//! and wraps in release builds. `duration_reported_overflow_returns_none`
//! rejects both outcomes. Run this file in both profiles through
//! `make test-one DIR=packages/libs/SubstrateML/rust`, with
//! `CARGO_TEST_ARGS="--release --test main conflict_projection_overflow::"`
//! for the release profile.

use substrate_ml::conflict_projection::*;

/// The duration suffixes the normalizer accepts, with their multipliers.
/// Enumerated rather than sampled: a suffix added later without a
/// checked multiply would slip past a single-suffix test.
const DURATION_SUFFIXES: &[(&str, i64)] = &[("min", 60), ("h", 3600), ("s", 1)];

// ---------------------------------------------------------------------------
// duration
// ---------------------------------------------------------------------------

/// The reporter's input. `i64::MAX * 3600` overflows; the answer is nothing.
#[test]
fn duration_reported_overflow_returns_none() {
    assert!(normalize::duration("9223372036854775807h").is_none());
}

/// `i64::MAX` and `i64::MIN` against every suffix. `s` has multiplier 1,
/// so the extremes are exactly representable and must still be ACCEPTED —
/// overflow is rejected, but no maximum duration is imposed.
#[test]
fn duration_extremes_rejected_only_where_they_overflow() {
    for &(suffix, mult) in DURATION_SUFFIXES {
        for extreme in [i64::MAX, i64::MIN] {
            let raw = format!("{extreme}{suffix}");
            let got = normalize::duration(&raw);
            match extreme.checked_mul(mult) {
                None => assert!(got.is_none(), "{raw} overflows but was accepted: {got:?}"),
                Some(seconds) => assert_eq!(
                    got.map(|v| v.canonical_bytes()),
                    Some(format!("dur:{seconds}")),
                    "{raw} is representable and must still normalize"
                ),
            }
        }
    }
}

/// Ordinary durations normalize to the literals `conflict_projection_golden.rs`
/// pins, so a checked-arithmetic change cannot quietly alter results.
#[test]
fn duration_valid_inputs_unchanged() {
    assert_eq!(normalize::duration("1h").unwrap().canonical_bytes(), "dur:3600");
    assert_eq!(normalize::duration("60 min").unwrap().canonical_bytes(), "dur:3600");
    assert_eq!(normalize::duration("30s").unwrap().canonical_bytes(), "dur:30");
    assert_eq!(normalize::duration("-1h").unwrap().canonical_bytes(), "dur:-3600");
    assert!(normalize::duration("about an hour").is_none());
}

// ---------------------------------------------------------------------------
// budget_ceiling — every scaling site uses `checked_*`; these assertions pin
// all three sites.
// ---------------------------------------------------------------------------

/// Overflow in the fractional scaling loop: `i64::MAX * 10`.
#[test]
fn budget_ceiling_fraction_scaling_overflow_returns_none() {
    assert!(normalize::budget_ceiling("9223372036854775807.5").is_none());
}

/// Overflow in the fraction ADD, not the scaling multiply.
/// `922337203685477580 * 10 == 9223372036854775800` still fits; adding the
/// trailing `9` does not. This site is a separate `checked_add`.
#[test]
fn budget_ceiling_fraction_add_overflow_returns_none() {
    assert_eq!(922_337_203_685_477_580_i64.checked_mul(10), Some(9_223_372_036_854_775_800));
    assert!(normalize::budget_ceiling("922337203685477580.9").is_none());
}

/// Overflow in the suffix multiply, for every scaling suffix.
#[test]
fn budget_ceiling_suffix_multiply_overflow_returns_none() {
    for suffix in ["k", "m"] {
        let raw = format!("9223372036854775807{suffix}");
        assert!(normalize::budget_ceiling(&raw).is_none(), "{raw} was accepted");
    }
    // No suffix, no multiply: i64::MAX is representable and stays accepted.
    assert_eq!(
        normalize::budget_ceiling("9223372036854775807").unwrap().canonical_bytes(),
        "d:9223372036854775807"
    );
}

/// Ordinary money normalizes to the same literals as the golden corpus.
#[test]
fn budget_ceiling_valid_inputs_unchanged() {
    assert_eq!(
        normalize::budget_ceiling("1,500k USD").unwrap().canonical_bytes(),
        "d:1500000"
    );
    assert_eq!(normalize::budget_ceiling("$1.5m").unwrap().canonical_bytes(), "d:1500000");
    assert_eq!(normalize::budget_ceiling("12.50").unwrap().canonical_bytes(), "d:12.5");
    assert_eq!(normalize::budget_ceiling("-0.125").unwrap().canonical_bytes(), "d:-0.125");
    assert!(normalize::budget_ceiling("about five").is_none());
}
