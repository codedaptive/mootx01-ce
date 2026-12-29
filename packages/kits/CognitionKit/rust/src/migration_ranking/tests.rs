// codechi:test zit
//! Fixtures F1–F7.
use super::*;
use super::support::{outcome, s};

// F1 / F2 — duplicate detection
#[test]
fn f1_f2_first_duplicate() {
    assert_eq!(first_duplicate(&s(&["a", "b", "c"])), None);
    assert_eq!(
        first_duplicate(&s(&["x", "y", "x", "y"])),
        Some("x".to_string())
    );
    assert_eq!(first_duplicate(&[]), None);
}

// F3 — lost-concept union, sorted + deduped
#[test]
fn f3_lost_concepts() {
    assert_eq!(lost_concepts(&s(&["b"]), &s(&["a", "b"])), s(&["a", "b"]));
    assert_eq!(lost_concepts(&[], &[]), Vec::<String>::new());
    assert_eq!(
        lost_concepts(&s(&["z", "m"]), &s(&["m", "a"])),
        s(&["a", "m", "z"])
    );
}

// F4 — origin partition by empty-after-trim content
#[test]
fn f4_partition_origin() {
    let entries = vec![
        ("a".to_string(), "hi".to_string()),
        ("b".to_string(), "   ".to_string()),
        ("c".to_string(), "yo".to_string()),
    ];
    let (migratable, dropped) = partition_origin(&entries);
    assert_eq!(migratable, s(&["a", "c"]));
    assert_eq!(dropped, s(&["b"]));
}

// F5 — four clean equal-score plans rank alphabetically
#[test]
fn f5_rank_equal_scores_tie_break_by_name() {
    let outcomes = vec![
        outcome("delta", 1.0, 1.0, &[]),
        outcome("alpha", 1.0, 1.0, &[]),
        outcome("charlie", 1.0, 1.0, &[]),
        outcome("bravo", 1.0, 1.0, &[]),
    ];
    let r = rank(&outcomes);
    assert_eq!(
        r.rankings
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha", "bravo", "charlie", "delta"]
    );
    assert_eq!(r.winner, Some("alpha".to_string()));
    assert!(r.disqualified.is_empty());
}

// F6 — a lost plan is disqualified, never ranked
#[test]
fn f6_rank_disqualifies_lost_plan() {
    let outcomes = vec![
        outcome("clean", 1.0, 1.0, &[]),
        outcome("lossy", 0.5, 0.5, &["x"]),
    ];
    let r = rank(&outcomes);
    assert_eq!(
        r.rankings
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        vec!["clean"]
    );
    assert_eq!(
        r.disqualified
            .iter()
            .map(|d| d.name.as_str())
            .collect::<Vec<_>>(),
        vec!["lossy"]
    );
    assert_eq!(r.disqualified[0].lost_concepts, s(&["x"]));
    assert_eq!(r.winner, Some("clean".to_string()));
}

// F7 — distinct scores rank strictly descending; combined = overlap*mrr
#[test]
fn f7_rank_distinct_scores_descending() {
    let outcomes = vec![
        outcome("low", 0.2, 0.5, &[]),  // 0.10
        outcome("high", 0.8, 1.0, &[]), // 0.80
        outcome("mid", 0.5, 0.8, &[]),  // 0.40
    ];
    let r = rank(&outcomes);
    assert_eq!(
        r.rankings
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        vec!["high", "mid", "low"]
    );
    assert!((r.rankings[0].combined_score - 0.8).abs() < 1e-6);
    assert_eq!(r.winner, Some("high".to_string()));
}

// Empty input -> empty result, no winner.
#[test]
fn rank_empty() {
    let r = rank(&[]);
    assert!(r.rankings.is_empty());
    assert!(r.disqualified.is_empty());
    assert_eq!(r.winner, None);
}
