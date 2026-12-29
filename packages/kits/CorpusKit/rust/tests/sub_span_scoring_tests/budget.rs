// codechi:test zit
use super::*;

#[test]
fn budget_defaults_are_the_documented_bound() {
    assert_eq!(SubSpanBudget::DEFAULT.max_record_bytes, 16_384);
    assert_eq!(SubSpanBudget::DEFAULT.max_windows, 1_024);
    assert_eq!(SubSpanBudget::default(), SubSpanBudget::DEFAULT);
}

#[test]
fn window_budget_stops_the_walk_in_caller_order_and_names_the_unscored() {
    let provider = CountingRoutingProvider::new();
    let source = MapContentSource::new(vec![
        ("c1", EIGHT_TOKENS),
        ("c2", EIGHT_TOKENS),
        ("c3", EIGHT_TOKENS),
    ]);
    let budget = SubSpanBudget { max_record_bytes: 16_384, max_windows: 3 };
    let outcome = sub_span_scoring::score(
        "target", &["c1", "c2", "c3"], &source, &provider, 4, 0, budget);
    // c1 takes two windows, c2 one (partial, still scored), c3 none.
    assert_eq!(outcome.windows_embedded, 3);
    assert!(outcome.truncated, "the aggregate budget stopped the walk");
    assert_eq!(outcome.unscored_ids, vec!["c3".to_string()]);
    assert!(outcome.scores.contains_key("c1"));
    assert!(outcome.scores.contains_key("c2"), "a partially embedded candidate is scored over its windows");
    assert!(!outcome.scores.contains_key("c3"));
    assert_eq!(provider.calls(), 1 + 3, "one query embedding plus exactly max_windows sub-span embeddings");

    // The caller's order decides who the budget reaches: reversed, c3 wins.
    let provider = CountingRoutingProvider::new();
    let budget = SubSpanBudget { max_record_bytes: 16_384, max_windows: 1 };
    let outcome = sub_span_scoring::score(
        "target", &["c3", "c1"], &source, &provider, 4, 0, budget);
    assert!(outcome.scores.contains_key("c3"));
    assert_eq!(outcome.unscored_ids, vec!["c1".to_string()]);
    assert!(outcome.truncated);
}

#[test]
fn window_budget_that_covers_every_window_does_not_truncate() {
    let provider = CountingRoutingProvider::new();
    let source = MapContentSource::new(vec![("c1", EIGHT_TOKENS), ("c2", EIGHT_TOKENS)]);
    let budget = SubSpanBudget { max_record_bytes: 16_384, max_windows: 4 };
    let outcome = sub_span_scoring::score(
        "target", &["c1", "c2"], &source, &provider, 4, 0, budget);
    assert_eq!(outcome.windows_embedded, 4);
    assert!(!outcome.truncated);
    assert!(outcome.unscored_ids.is_empty());
    assert_eq!(outcome.scores.len(), 2);
}

#[test]
fn record_byte_cap_bounds_the_windows_one_record_produces() {
    let provider = CountingRoutingProvider::new();
    let source = MapContentSource::new(vec![("c1", EIGHT_TOKENS)]);
    // "target a" is 8 bytes: one token window instead of two.
    let budget = SubSpanBudget { max_record_bytes: 8, max_windows: 1_024 };
    let outcome = sub_span_scoring::score("target", &["c1"], &source, &provider, 4, 0, budget);
    assert_eq!(outcome.windows_embedded, 1, "the cap left one window");
    assert!(!outcome.truncated, "the byte cap is a constant of the measure, not a truncation");
    assert!(outcome.unscored_ids.is_empty());
    assert!(outcome.scores.contains_key("c1"));
}

#[test]
fn capped_text_cuts_on_a_scalar_boundary() {
    // "target " is 7 bytes; "é" is 2 bytes (0xC3 0xA9). A cap of 8 lands
    // inside the scalar and steps back to 7.
    assert_eq!(sub_span_scoring::capped_text("target é", 8), "target ");
    assert_eq!(sub_span_scoring::capped_text("target é", 9), "target é");
    assert_eq!(sub_span_scoring::capped_text("target", 100), "target");
    assert_eq!(sub_span_scoring::capped_text("é", 1), "");
}
