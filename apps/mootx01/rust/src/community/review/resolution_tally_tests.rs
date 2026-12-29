// codechi:test zut
use super::ResolutionTally;
use serde_json::json;

#[test]
fn refusal_prioritizes_ever_accepted_and_clears_after_erasure() {
    assert_eq!(ResolutionTally::default().refusal(), Some("above-unlock"));
    assert_eq!(ResolutionTally { ever_accepted_kept:true, ..Default::default() }.refusal(), Some("ever-accepted"));
    assert_eq!(ResolutionTally { erased:1, ever_accepted_kept:true, ..Default::default() }.refusal(), None);
}

#[test]
fn outcome_is_applied_without_kept_or_skipped() {
    assert_eq!(ResolutionTally { erased:1, ..Default::default() }.outcome()["structuredContent"], json!({"outcome":"applied"}));
}

#[test]
fn outcome_is_partial_when_records_are_kept_or_skipped() {
    assert_eq!(ResolutionTally { kept_ids:vec!["a".into()], skipped:2, ..Default::default() }.outcome()["structuredContent"],
        json!({"outcome":"partiallyApplied", "keptMemoryIDs":["a"], "skippedCount":2}));
    assert_eq!(ResolutionTally { skipped:1, ..Default::default() }.outcome()["structuredContent"],
        json!({"outcome":"partiallyApplied", "keptMemoryIDs":[], "skippedCount":1}));
}
