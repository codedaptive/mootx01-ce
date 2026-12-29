// codechi:test zit
// brain/review_queue/review_queue_tests.rs — unit tests of the review-queue
// family, weight and ranking functions.

use super::*;

fn entry(id: &str, tier: u8, contested: bool, weight: f64, recency: &str) -> ReviewQueueEntry {
    ReviewQueueEntry {
        tunnel_id: id.to_string(),
        tier,
        contested,
        weight,
        recency_iso: recency.to_string(),
    }
}

#[test]
fn model_family_splits_on_first_dash_or_colon() {
    assert_eq!(model_family("apple-onboard"), "apple");
    assert_eq!(model_family("claude"), "claude");
    assert_eq!(model_family("dream-adjudicator@1"), "dream");
    assert_eq!(model_family("claude:haiku"), "claude");
    assert_eq!(model_family("a:b-c"), "a");
}

#[test]
fn weight_counts_distinct_endorsers_with_family_diversity_bonus() {
    // Idempotent votes: duplicates collapse.
    assert_eq!(endorsement_weight(&["claude", "claude"]), 1.0);
    // Same family, two ids: no bonus.
    assert_eq!(endorsement_weight(&["claude", "claude:haiku"]), 2.0);
    // Two families: +1.0 bonus.
    assert_eq!(endorsement_weight(&["claude", "apple-onboard"]), 3.0);
    assert_eq!(endorsement_weight(&[]), 0.0);
}

#[test]
fn rank_orders_tier_then_contested_then_weight_then_recency_then_id() {
    let ranked = rank(vec![
        entry("t3-heavy", 3, false, 9.0, "2026-08-07T12:00:00Z"),
        entry("t1-light", 1, false, 0.0, "2026-08-01T00:00:00Z"),
        entry("t2-contested", 2, true, 1.0, "2026-08-02T00:00:00Z"),
        entry("t2-heavy", 2, false, 5.0, "2026-08-07T12:00:00Z"),
        entry("t2-b", 2, false, 2.0, "2026-08-03T00:00:00Z"),
        entry("t2-a", 2, false, 2.0, "2026-08-03T00:00:00Z"),
    ]);
    let ids: Vec<&str> = ranked.iter().map(|e| e.tunnel_id.as_str()).collect();
    // Tier band first (a strong tier-3 never outranks a weak
    // tier-1); contested tops its band despite lower weight; equal
    // weight+recency breaks on id.
    assert_eq!(
        ids,
        vec!["t1-light", "t2-contested", "t2-heavy", "t2-a", "t2-b", "t3-heavy"]
    );
}
