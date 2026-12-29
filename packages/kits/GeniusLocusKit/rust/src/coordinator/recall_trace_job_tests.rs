use super::RecallTraceJob;
use locus_kit::recall_trace_item::RecallTraceItem;

#[test]
fn recall_trace_job_payload_bytes() {
    let item = RecallTraceItem {
        id: "00000000-0000-4000-8000-000000000001".into(),
        target: "drawer-1".into(),
        recalled_at: "2024-03-05T06:26:40.250Z".into(),
        score: Some(0.5),
        operational_bitmap: 0,
        door: Some("test-door".into()),
        composition: None,
        lane_ranks: Some("{\"locus\":1}".into()),
    };
    let payload = serde_json::to_vec(&RecallTraceJob::new(&[item], 1_709_620_000_250)).unwrap();
    assert_eq!(payload, br#"{"rows":[{"id":"00000000-0000-4000-8000-000000000001","target":"drawer-1","recalled_at":"2024-03-05T06:26:40.250Z","score":0.5,"operational_bitmap":0,"door":"test-door","composition":null,"lane_ranks":"{\"locus\":1}"}],"recalled_at_millis":1709620000250}"#);
}
