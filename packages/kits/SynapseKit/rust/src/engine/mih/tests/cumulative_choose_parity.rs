// codechi:test zit
//! The `cumulative_choose` parity gate.

use super::*;

// ── cumulative_choose parity gate ────────────────────────────────────────
//
// These values are a conformance gate. Changing `cumulative_choose` changes
// the radius at which the enumeration budget falls back.

#[test]
fn cumulative_choose_sub_bits_8() {
    // C(8,0)=1, C(8,1)=8, C(8,2)=28, C(8,3)=56, C(8,4)=70
    assert_eq!(cumulative_choose(8, 0), 1);
    assert_eq!(cumulative_choose(8, 1), 9);    // 1+8
    assert_eq!(cumulative_choose(8, 2), 37);   // 1+8+28
    assert_eq!(cumulative_choose(8, 3), 93);   // 1+8+28+56
    assert_eq!(cumulative_choose(8, 4), 163);  // 1+8+28+56+70
}

#[test]
fn cumulative_choose_sub_bits_16() {
    // C(16,0)=1, C(16,1)=16, C(16,2)=120, C(16,3)=560, C(16,4)=1820
    assert_eq!(cumulative_choose(16, 0), 1);
    assert_eq!(cumulative_choose(16, 1), 17);
    assert_eq!(cumulative_choose(16, 2), 137);
    assert_eq!(cumulative_choose(16, 3), 697);
    assert_eq!(cumulative_choose(16, 4), 2517);
}

#[test]
fn cumulative_choose_sub_bits_32() {
    // C(32,0)=1, C(32,1)=32, C(32,2)=496, C(32,3)=4960
    assert_eq!(cumulative_choose(32, 0), 1);
    assert_eq!(cumulative_choose(32, 1), 33);
    assert_eq!(cumulative_choose(32, 2), 529);
    assert_eq!(cumulative_choose(32, 3), 5489);
}

#[test]
fn cumulative_choose_sub_bits_64() {
    // C(64,0)=1, C(64,1)=64, C(64,2)=2016, C(64,3)=41664, C(64,4)=635376
    assert_eq!(cumulative_choose(64, 0), 1);
    assert_eq!(cumulative_choose(64, 1), 65);
    assert_eq!(cumulative_choose(64, 2), 2081);
    assert_eq!(cumulative_choose(64, 3), 43745);
    assert_eq!(cumulative_choose(64, 4), 679121);
}

#[test]
fn cumulative_choose_zero_rho_always_one() {
    // Σ_{d=0..0} C(n,0) = 1 for all n.
    for n in [8u32, 16, 32, 64] {
        assert_eq!(cumulative_choose(n, 0), 1, "sub_bits={}", n);
    }
}

#[test]
fn cumulative_choose_rho_ge_sub_bits_caps_at_2n() {
    // Σ_{d=0..n} C(n,d) = 2^n when rho >= sub_bits.
    assert_eq!(cumulative_choose(8, 8),   256);  // 2^8
    assert_eq!(cumulative_choose(8, 100), 256);  // clamped
}

/// Verify cumulative_choose matches the actual colex enumeration count
/// for all conformance-gated (sub_bits, rho) pairs.
#[test]
fn cumulative_choose_matches_actual_enumeration_count() {
    for &sb in &[8u32, 16, 32, 64] {
        for rho in 0u32..=4 {
            let mut count: usize = 0;
            colex_flip_masks(sb, rho, |_| { count += 1; });
            let computed = cumulative_choose(sb, rho);
            assert_eq!(computed, count,
                "cumulative_choose({}, {})={} but colex_flip_masks generated {}",
                sb, rho, computed, count);
        }
    }
}
