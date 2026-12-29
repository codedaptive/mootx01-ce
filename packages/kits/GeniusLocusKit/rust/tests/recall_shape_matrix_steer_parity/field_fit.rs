// codechi:test zit
// (a)-(b): the fieldFit column is RecallShape-steerable.

use super::support::{finals, matrix_req, seed_matrix_tier, shape, NOW};
use super::two_drawer_estate;

// MARK: - (a) fieldFit weight 0 zeroes the fieldFit column's effect

/// With a seeded MatrixTier making the fieldFit column non-zero, excluding the
/// fieldFit column (weight 0) must change at least one fused final relative to the
/// neutral (nil) recall — the column contributed mass that exclusion removes.
#[test]
fn field_fit_weight_zero_excludes_column() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);

    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("fieldFit", 0.0)]))), NOW + 11)
        .expect("excluded");

    let neutral_finals = finals(&neutral);
    let changed = excluded.hits.iter().any(|hit| {
        neutral_finals.get(&hit.id).is_some_and(|b| *b != hit.score.final_score)
    });
    assert!(
        changed,
        "excluding the fieldFit column (w=0) must change at least one fused final"
    );
}

// MARK: - (b) fieldFit weight < 0 subtracts — strictly lower than weight 0

/// Demotion vs exclusion are distinct: fieldFit weight `-1` SUBTRACTS the column
/// mass while weight `0` merely drops it. For every drawer present in both
/// results, the suppressed (w<0) fused final must be at/below the excluded (w=0)
/// final, and at least one strictly below — the subtracted column mass is the gap.
#[test]
fn field_fit_negative_weight_subtracts() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);

    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("fieldFit", 0.0)]))), NOW + 10)
        .expect("excluded");
    let suppressed = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("fieldFit", -1.0)]))), NOW + 11)
        .expect("suppressed");

    let excluded_finals = finals(&excluded);
    let mut saw_strictly_lower = false;
    for hit in &suppressed.hits {
        if let Some(zero_final) = excluded_finals.get(&hit.id) {
            assert!(
                hit.score.final_score <= zero_final + 1e-6,
                "suppressed fieldFit final must not exceed the excluded final; {}: w<0={} w0={}",
                hit.id, hit.score.final_score, zero_final
            );
            if hit.score.final_score < zero_final - 1e-6 {
                saw_strictly_lower = true;
            }
        }
    }
    assert!(
        saw_strictly_lower,
        "fieldFit w=-1 must subtract mass — at least one drawer strictly below the w=0 final"
    );
}
