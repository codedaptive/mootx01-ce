// codechi:test rit
// brain/signals/vector_similarity/ladder_tests.rs — the ladder cut's rungs.

use super::ladder_neighbours;
use synapsekit::VectorMatch;

/// Synthetic match list: `groups` = (distance, count) runs in order.
fn matches(groups: &[(i32, usize)]) -> Vec<VectorMatch> {
    let mut out = Vec::new();
    let mut n = 0usize;
    for &(distance, count) in groups {
        for _ in 0..count {
            out.push(VectorMatch {
                item_id: format!("{:04}", n),
                distance,
                model_id: "m".to_string(),
                generation: 0,
                score: None,
            });
            n += 1;
        }
    }
    out
}

fn fetch(pool: &[VectorMatch]) -> impl FnMut(usize) -> Result<Vec<VectorMatch>, ()> + '_ {
    move |limit| Ok(pool.iter().take(limit).cloned().collect())
}

/// Rung 1: a boundary inside the ×3 pool, at or after `units`, cuts there.
#[test]
fn rung1_boundary_after_units_cuts() {
    let pool = matches(&[(0, 1), (1, 9), (2, 8)]); // 18 rows; boundary at 10
    let (out, non_unique) = ladder_neighbours(5, fetch(&pool));
    assert!(!non_unique);
    assert_eq!(out.len(), 10, "cut lands at the d1→d2 boundary (index 10)");
    assert!(out.iter().all(|m| m.distance <= 1));
}

/// Rung 2: no boundary in ×3, boundary appears in ×6.
#[test]
fn rung2_boundary_in_wider_pool_cuts() {
    let pool = matches(&[(1, 20), (2, 12)]); // ×3=15 all d1; ×6=30 boundary at 20
    let (out, non_unique) = ladder_neighbours(5, fetch(&pool));
    assert!(!non_unique);
    assert_eq!(out.len(), 20, "cut lands at the d1→d2 boundary (index 20)");
}

/// Rung 3: no boundary in ×6, but one INSIDE units.
#[test]
fn rung3_boundary_inside_units_cuts() {
    let pool = matches(&[(0, 2), (1, 40)]); // boundary only at index 2
    let (out, non_unique) = ladder_neighbours(5, fetch(&pool));
    assert!(!non_unique);
    assert_eq!(out.len(), 2, "the only boundary is inside units — cut there");
}

/// Rung 4: one giant tie group — nothing returned, flagged non-unique.
#[test]
fn rung4_one_tie_group_returns_nothing_flagged() {
    let pool = matches(&[(1, 40)]);
    let (out, non_unique) = ladder_neighbours(5, fetch(&pool));
    assert!(non_unique);
    assert!(out.is_empty());
}

/// Exhausted pool: complete result, returned whole, never flagged.
#[test]
fn exhausted_pool_returns_whole() {
    let pool = matches(&[(1, 7)]); // fewer than units×3
    let (out, non_unique) = ladder_neighbours(5, fetch(&pool));
    assert!(!non_unique);
    assert_eq!(out.len(), 7);
}
