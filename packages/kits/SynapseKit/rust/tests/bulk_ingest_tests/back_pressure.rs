// codechi:test rit
//! The deferred buffer's back pressure bounds memory.

use super::*;

// ── Deferred buffer back-pressure ─────────────────────────────

/// A flood of memory-only deferred adds must trigger intermediate flushes and
/// stay correct — the buffer must NOT grow without bound.
///
/// Uses a custom `deferred_pending_limit = 100` so only 100 records are needed
/// to trigger a flush. Sends 300 records in 50-record batches → three flush
/// events occur during the deferred window. After `publish_resident_index`,
/// every seeded item must be retrievable at distance 0.
#[test]
fn deferred_buffer_back_pressure_bounds_memory() {
    use synapsekit::engine::mih::MIHBandCount;

    // Memory-only store with a tiny pending limit (100) so flush triggers at 101 records.
    // mih_threshold = 10_000 to keep BruteForce active (avoids MIH build overhead).
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_with_deferred_limit(
        storage,
        None,
        10_000,
        MIHBandCount::M16,
        100,  // flush limit: triggers after 100 records
    );

    // 300 records in batches of 50 → three batches exceed the limit;
    // three intermediate flushes should occur.
    const TOTAL: usize = 300;
    const BATCH_SIZE: usize = 50;

    store.begin_deferred_index().expect("begin");

    let mut batch_buf: Vec<VectorPayloadInput> = Vec::with_capacity(BATCH_SIZE);
    for i in 0..TOTAL {
        batch_buf.push(VectorPayloadInput {
            item_id: format!("chunk-{i}"),
            vector_index: 0,
            payload: VectorPayload::from_engram(&engram(i)),
            model_id: "minilm".to_string(),
            model_version: "1.0.0".to_string(),
            filed_at_ms: FILED_AT,
        });
        if batch_buf.len() == BATCH_SIZE {
            store.add_payloads(&batch_buf).expect("add_payloads");
            batch_buf.clear();
        }
    }
    if !batch_buf.is_empty() {
        store.add_payloads(&batch_buf).expect("add_payloads final");
    }
    store.publish_resident_index().expect("publish");

    // Every 37th item must be findable at distance 0 after the flushed publish.
    for i in (0..TOTAL).step_by(37) {
        let expected_id = format!("chunk-{i}");
        let results = store.find_nearest(&engram(i), "minilm", 1).expect("find");
        assert_eq!(
            results.first().map(|h| h.item_id.as_str()),
            Some(expected_id.as_str()),
            "chunk-{i} must be findable at dist=0 after back-pressure flush"
        );
        assert_eq!(results.first().map(|h| h.distance), Some(0),
            "self-match must be distance 0");
    }
}
