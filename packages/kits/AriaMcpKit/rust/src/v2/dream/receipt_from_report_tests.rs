// codechi:test zit
use super::receipt_from_report::receipt_from_report;
use super::test_support::report_with_pairs;
use super::V2DreamedTunnelPair;

#[test]
fn receipt_from_report_carries_dreamed_tunnel_pairs() {
    let receipt = receipt_from_report(report_with_pairs(&[("a", "b"), ("c", "d")]), 4, 5, Some(6), Some(7), Some(8));
    assert_eq!(receipt.dreamed_tunnel_pairs, vec![
        V2DreamedTunnelPair { source_drawer_id: "a".to_owned(), target_drawer_id: "b".to_owned() },
        V2DreamedTunnelPair { source_drawer_id: "c".to_owned(), target_drawer_id: "d".to_owned() },
    ]);
    assert_eq!(receipt.proposals_emitted, Vec::<String>::new());
    assert_eq!(receipt.candidates_considered, 7);
    assert_eq!(receipt.suppressed_duplicates, 3);
    assert_eq!(receipt.below_threshold, 1);
    assert_eq!(receipt.contradictions_proposed, 4);
    assert_eq!(receipt.contradiction_candidates_borderline, 5);
    assert_eq!(receipt.subjects_backfilled, Some(6));
    assert_eq!(receipt.associations_written, Some(7));
    assert_eq!(receipt.associations_non_unique_probes, Some(8));
    let data = serde_json::to_value(&receipt).expect("serialize receipt");
    assert_eq!(data["dreamedTunnelPairs"], serde_json::json!([
        {"sourceDrawerId": "a", "targetDrawerId": "b"},
        {"sourceDrawerId": "c", "targetDrawerId": "d"}
    ]));
    assert_eq!(data["proposalsEmitted"], serde_json::json!([]));
}

#[test]
fn receipt_without_pairs_serializes_an_empty_array() {
    let receipt = receipt_from_report(report_with_pairs(&[]), 0, 0, None, None, None);
    let data = serde_json::to_value(&receipt).expect("serialize receipt");
    assert_eq!(data["dreamedTunnelPairs"], serde_json::json!([]));
}
