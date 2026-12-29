// codechi:test rit
// ingest_job.rs: the IngestJob payload: its text, its Job round trip and its wire shape.

use super::*;

/// Characterization: the serialized queue job embeds the full verbatim text. This documents
/// a known defect, not a contract. The queue payload is due to carry IDs, revision, digest and
/// cursor instead, and this test changes with that payload change.
#[test]
fn ingest_queue_job_carries_verbatim_text() {
    let text = "Verbatim content should not ride the queue.";
    let job = IngestJob::new("drawer-q".to_string(), text.to_string(), 1_700_000_000_000);
    let payload = serde_json::to_string(&job).expect("serialize");
    assert!(payload.contains("Verbatim content should not ride the queue."));
}

/// The IngestJob payload survives a QueueKit Job encode/decode round-trip,
/// preserving the sourceID, text, and (sub-second) capture instant.
#[test]
fn ingest_job_round_trips_through_job() {
    let captured_millis = 1_700_000_000_500_i64; // .5 s past the second
    let payload = IngestJob::new(
        "drawer-123".to_string(),
        "round-trip payload text".to_string(),
        captured_millis,
    );
    let stream_id = StreamId("encode".to_string());
    let hlc = HLC { physical_time: 42, logical_count: 0, node_id: 1 };
    let job = payload.to_job(stream_id.clone(), hlc).expect("to_job");
    let decoded = IngestJob::from_job(&job).expect("from_job");

    assert_eq!(decoded.source_id, "drawer-123");
    assert_eq!(decoded.text, "round-trip payload text");
    // Capture instant round-trips exactly (millisecond precision).
    assert_eq!(decoded.captured_at_millis(), captured_millis);
    assert_eq!(job.stream_id, stream_id);
}

/// The IngestJob JSON keys match the Swift `Codable` property names exactly
/// (`sourceID`, `text`, `capturedAtISO8601`) so the queue wire format
/// byte-agrees across ports — the cross-port wire contract.
#[test]
fn ingest_job_json_shape_matches_swift() {
    let job = IngestJob::new("drawer-1".to_string(), "hello".to_string(), 1_700_000_000_000);
    let json: serde_json::Value =
        serde_json::from_slice(&serde_json::to_vec(&job).unwrap()).unwrap();
    assert_eq!(json["sourceID"], "drawer-1");
    assert_eq!(json["text"], "hello");
    // ISO8601 with fractional seconds and a trailing Z.
    assert_eq!(json["capturedAtISO8601"], "2023-11-14T22:13:20.000Z");
    // Exactly three keys — no estate uuid / model id (those were GLK concerns).
    assert_eq!(json.as_object().unwrap().len(), 3);
}
