// codechi:test zut
use super::*;

/// The declared set is exactly the three clusters plus the tombstone, so
/// the audit gate and the readers cannot drift apart.
#[test]
fn declared_set_is_the_clusters_plus_tombstone() {
    let mut expected: Vec<i64> = CURRENTLY_BELIEVED
        .iter()
        .chain(KNEW_PAST)
        .chain(TERMINAL)
        .copied()
        .collect();
    expected.push(33);
    expected.sort();
    let mut declared = DECLARED.to_vec();
    declared.sort();
    assert_eq!(declared, expected);
}

/// Only raws 0-3 are currently believed. Every other raw, declared or
/// not, is retired.
#[test]
fn only_cluster_a_is_currently_believed() {
    for raw in 0..64i64 {
        assert_eq!(is_currently_believed(raw), raw <= 3, "raw {raw}");
    }
}

/// The retired complement below B is exactly 4-15, so the split between
/// the indexed `>= 16` read and the plain `IN 4..=15` read covers every
/// retired raw once.
#[test]
fn undeclared_below_b_is_the_gap_between_a_and_b() {
    let expected: Vec<i64> = (4..16).collect();
    assert_eq!(UNDECLARED_BELOW_B, expected.as_slice());
}
