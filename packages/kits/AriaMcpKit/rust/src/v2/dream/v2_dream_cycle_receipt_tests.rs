// codechi:test zut
use super::V2DreamCycleReceipt;

#[test]
fn completed_receipt_retains_fixture_fields_and_proposal_order() {
    let receipt = V2DreamCycleReceipt {
        candidates_considered: 7,
        proposals_emitted: vec!["drawer-a".to_owned(), "drawer-b".to_owned()],
        dreamed_tunnel_pairs: Vec::new(),
        suppressed_duplicates: 2,
        below_threshold: 1,
        contradictions_proposed: 4,
        contradiction_candidates_borderline: 5,
        subjects_backfilled: Some(6),
        associations_written: Some(7),
        associations_non_unique_probes: Some(8),
    };
    assert_eq!(receipt.proposals_emitted, ["drawer-a", "drawer-b"]);
    assert_eq!(receipt.contradictions_proposed, 4);
    assert_eq!(receipt.contradiction_candidates_borderline, 5);
    assert_eq!(receipt.subjects_backfilled, Some(6));
    assert_eq!(receipt.associations_written, Some(7));
    assert_eq!(receipt.associations_non_unique_probes, Some(8));
    let data = serde_json::to_value(&receipt).expect("fixture serialization");
    assert_eq!(data["candidatesConsidered"], 7);
    assert_eq!(data["proposalsEmitted"], serde_json::json!(["drawer-a", "drawer-b"]));
    assert_eq!(data["suppressedDuplicates"], 2);
    assert_eq!(data["belowThreshold"], 1);
    assert_eq!(data["contradictionsProposed"], 4);
    assert_eq!(data["contradictionCandidatesBorderline"], 5);
    assert_eq!(data["subjectsBackfilled"], 6);
    assert_eq!(data["associationsWritten"], 7);
    assert_eq!(data["associationsNonUniqueProbes"], 8);
    assert!(data.get("candidates_considered").is_none());
}
