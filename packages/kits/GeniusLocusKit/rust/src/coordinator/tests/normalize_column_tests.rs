// codechi:test zit
// GENIUSLOCUSKIT_SPEC.md:5552-5553 — absent and measured-uniform columns.

use super::*;

#[test]
fn uniform_columns_normalize() {
    for (name, mut column, count, expected) in [
        ("zero", vec![0.0, 0.0], 2, vec![0.0, 0.0]),
        ("positive", vec![0.7, 0.7], 2, vec![0.5, 0.5]),
        ("negative", vec![-0.4, -0.4, -0.4, 9.0], 3, vec![0.5, 0.5, 0.5, 9.0]),
    ] {
        EstateCoordinator::normalize_column(&mut column, count);
        assert_eq!(column, expected, "{name}");
    }
}
