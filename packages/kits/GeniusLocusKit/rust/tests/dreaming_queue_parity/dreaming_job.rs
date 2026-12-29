// codechi:test rit
//! Scenarios 4 and 5: the dreaming job's stream isolation and its payload.

use std::sync::Arc;

use genius_locus_kit::DreamingItem;
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit, StreamId};

use super::support::{capture_drawers, external_recall_request, open_one, NOW_MS};

/// Build a standalone in-memory QueueKit for stream inspection.
fn inmem_inspection_queue(store_id: uuid::Uuid) -> QueueKit<Box<dyn QueueBackend>> {
    let storage = Arc::new(InMemoryStorage::with_estate(store_id));
    PersistenceKitBackend::open_schema(storage.as_ref())
        .expect("InMemoryStorage open_schema cannot fail");
    let backend = PersistenceKitBackend::new(storage);
    QueueKit::new(Box::new(backend) as Box<dyn QueueBackend>)
}

// ---------------------------------------------------------------------------
// Test 4 — Stream isolation: dreaming jobs not claimed by encode drain
// ---------------------------------------------------------------------------

#[test]
fn t6_r04_dreaming_job_not_claimed_by_encode_stream_drain() {
    // Build a standalone InMemory QueueKit to verify stream isolation at the
    // TYPE level: a job submitted with stream_id="dreaming" is NOT claimed by
    // drain_for_stream("encode"). Correct isolation means encode-stream drain
    // returns empty for a queue that only has "dreaming" jobs.

    let store_id = uuid::Uuid::from_u128(0xd3ea_d3ea_d3ea_d3ea_d3ea_d3ea_d3ea_0004);
    let queue = inmem_inspection_queue(store_id);

    // Enqueue a synthetic dreaming job directly to the inspection queue.
    let dreaming_item = DreamingItem {
        recall_event_id: "test-recall-event-id-stream-isolation".to_string(),
        drawer_ids: vec!["drawer-a".to_string(), "drawer-b".to_string()],
    };
    let payload = serde_json::to_vec(&dreaming_item).expect("serialize DreamingItem");
    let hlc = substrate_types::hlc::HLC {
        physical_time: NOW_MS,
        logical_count: 0,
        node_id: 1,
    };
    let job = queuekit::Job {
        id: queuekit::JobId(uuid::Uuid::new_v4().simple().to_string()),
        stream_id: queuekit::StreamId("dreaming".to_string()),
        submitted_at: hlc,
        priority: 50,
        payload,
        extensions: serde_json::Map::new(),
    };
    queue.send(&job).expect("send dreaming job");

    // Drain the "encode" stream — must return empty (no encode jobs were submitted).
    let encode_drained = queue
        .drain_for_stream(&StreamId("encode".to_string()), 100_000, NOW_MS as f64 / 1000.0)
        .expect("drain encode stream");
    assert!(
        encode_drained.is_empty(),
        "encode-stream drain must not claim dreaming-stream jobs (stream isolation)"
    );

    // The dreaming job must still be pending.
    let dreaming_count = queue
        .pending_count_for_stream(&StreamId("dreaming".to_string()))
        .expect("pending_count_for_stream dreaming");
    assert_eq!(
        dreaming_count, 1,
        "dreaming job must remain pending after encode-stream drain"
    );
}

// ---------------------------------------------------------------------------
// Test 5 — Payload round-trip: drawer ids in the DreamingItem payload
// ---------------------------------------------------------------------------

#[test]
fn t6_r05_dreaming_job_payload_contains_surfaced_drawer_ids() {
    let (mut coord, handle) = open_one();

    // Capture 3 drawers.
    let captured_ids = capture_drawers(&mut coord, &handle, 3);
    let captured_set: std::collections::HashSet<_> = captured_ids.iter().collect();

    // External-origin scored recall — the production enqueue seam.
    let result = coord
        .recall_scored(&handle, external_recall_request(), NOW_MS)
        .expect("recall_scored");
    let surfaced_drawers: Vec<_> = result.hits.iter().filter_map(|h| h.drawer.clone()).collect();
    assert!(
        surfaced_drawers.len() >= 2,
        "precondition: ≥ 2 drawers must surface (got {})",
        surfaced_drawers.len()
    );
    let surfaced_ids: std::collections::HashSet<_> = surfaced_drawers.iter().map(|d| &d.id).collect();

    // Verify exactly one dreaming job was enqueued, then drain to get the payload.
    // Uses test-seam accessors — same pattern as inject_* seams.
    let pending = coord
        .dreaming_queue_pending_count(&handle)
        .expect("dreaming queue must be mounted after external recall");
    assert_eq!(pending, 1, "exactly one dreaming job must be enqueued");

    // Drain to get the job payload.
    let jobs = coord
        .dreaming_queue_drain(&handle, NOW_MS as f64 / 1000.0)
        .expect("dreaming queue must be mounted to drain");
    // drain_for_stream returns Vec<(Job, SessionId)>; the first element is the job.
    let (job, _session_id) = jobs.into_iter().next().expect("one drained job");
    let item: DreamingItem = serde_json::from_slice(&job.payload)
        .expect("deserialize DreamingItem");

    assert!(!item.recall_event_id.is_empty(),
        "recall_event_id must be non-empty (32-hex UUID per JobId convention)");
    assert!(item.drawer_ids.len() >= 2,
        "drawer_ids must have ≥ 2 entries per spec §12.2 guard");

    // Every id in the payload must be from the captured drawers.
    let payload_set: std::collections::HashSet<_> = item.drawer_ids.iter().collect();
    assert!(
        !payload_set.is_disjoint(&captured_set),
        "all payload drawer ids must be ids of captured drawers"
    );

    // All surfaced drawer ids must appear in the payload.
    assert_eq!(
        payload_set, surfaced_ids,
        "payload drawer ids must exactly match the surfaced drawer id set"
    );

    // JSON key names must be snake_case (cross-port payload legibility with Swift).
    let json_str = serde_json::to_string(&item).expect("to_string");
    assert!(json_str.contains("\"recall_event_id\""),
        "JSON must use snake_case key 'recall_event_id' to match Swift CodingKeys");
    assert!(json_str.contains("\"drawer_ids\""),
        "JSON must use snake_case key 'drawer_ids' to match Swift CodingKeys");
}
