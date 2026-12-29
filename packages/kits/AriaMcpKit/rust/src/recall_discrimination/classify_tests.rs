// codechi:test zit
//! Tests for `classify`: each level, the all-zero vector and the Swift parity vectors.

use super::{classify, DiscriminationLevel};

#[test]
fn single_or_zero_results_return_single() {
    assert_eq!(classify(&[]), DiscriminationLevel::Single);
    assert_eq!(classify(&[1.0]), DiscriminationLevel::Single);
}

#[test]
fn clearly_separated_scores_return_high() {
    // topGap = (1.0 - 0.5) / 1.0 = 0.5 >= HIGH_MARGIN (0.25)
    assert_eq!(classify(&[1.0, 0.5, 0.3]), DiscriminationLevel::High);
}

#[test]
fn near_flat_scores_return_low() {
    // topGap = (1.0 - 0.98) / 1.0 = 0.02 < LOW_MARGIN (0.05)
    // spread = (1.0 - 0.95) / 1.0 = 0.05 < LOW_SPREAD (0.15)
    assert_eq!(classify(&[1.0, 0.98, 0.97, 0.95]), DiscriminationLevel::Low);
}

#[test]
fn medium_gap_returns_medium() {
    // topGap = (1.0 - 0.88) / 1.0 = 0.12  (>= LOW_MARGIN but < HIGH_MARGIN)
    assert_eq!(classify(&[1.0, 0.88, 0.50]), DiscriminationLevel::Medium);
}

#[test]
fn all_zero_scores_return_low() {
    // denom = EPS, topGap ≈ 0 / EPS ≈ 0 < LOW_MARGIN, spread ≈ 0 → Low
    assert_eq!(classify(&[0.0, 0.0, 0.0]), DiscriminationLevel::Low);
}

#[test]
fn two_items_high_gap_returns_high() {
    // topGap = (0.9 - 0.1) / 0.9 ≈ 0.89 >= HIGH_MARGIN
    assert_eq!(classify(&[0.9, 0.1]), DiscriminationLevel::High);
}

/// Parity: the same score vectors must produce the same level as Swift.
/// This is a cross-port contract: if you change a threshold in `classify.rs`,
/// update RecallDiscrimination.swift to match.
#[test]
fn parity_vectors_match_swift() {
    // Vector A: high separation → High
    assert_eq!(classify(&[1.0, 0.6]), DiscriminationLevel::High);
    // Vector B: flat spread, tiny gap → Low
    assert_eq!(classify(&[1.0, 0.99, 0.98, 0.97]), DiscriminationLevel::Low);
    // Vector C: medium separation → Medium
    assert_eq!(classify(&[1.0, 0.9, 0.4]), DiscriminationLevel::Medium);
}
