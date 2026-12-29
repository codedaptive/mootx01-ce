// codechi:test zit
use super::*;
use super::support::keys;

#[test]
fn empty_side_is_zero_with_counts() {
    let d = room_divergence(&keys(&["a", "b", "c"]), &[]);
    assert_eq!(d.divergence, DriftScore { jensen_shannon: 0.0, kl_divergence: 0.0 });
    assert_eq!((d.a_count, d.b_count), (3, 0));
    let d = room_divergence(&[], &keys(&["a"]));
    assert_eq!(d.divergence, DriftScore { jensen_shannon: 0.0, kl_divergence: 0.0 });
    assert_eq!((d.a_count, d.b_count), (0, 1));
}

#[test]
fn identical_distributions_are_zero() {
    // Same proportions (2:1) at different sizes.
    let d = room_divergence(&keys(&["x", "x", "y"]), &keys(&["y", "x", "x", "x", "y", "x"]));
    assert!(d.divergence.jensen_shannon.abs() < 1e-6, "got {}", d.divergence.jensen_shannon);
    assert!(d.divergence.kl_divergence.abs() < 1e-6, "got {}", d.divergence.kl_divergence);
    assert_eq!((d.a_count, d.b_count), (3, 6));
}

#[test]
fn disjoint_one_hot_is_one_bit() {
    // p = [1, 0], q = [0, 1], m = [0.5, 0.5]: JS = 0.5·log2(2) + 0.5·log2(2) = 1 bit.
    // KL(p‖q) skips every bin where p or q is 0, so it is 0.
    let d = room_divergence(&keys(&["cooking", "cooking"]), &keys(&["philosophy"]));
    assert!((d.divergence.jensen_shannon - 1.0).abs() < 1e-6, "got {}", d.divergence.jensen_shannon);
    assert!(d.divergence.kl_divergence.abs() < 1e-6, "got {}", d.divergence.kl_divergence);
    assert_eq!((d.a_count, d.b_count), (2, 1));
}
