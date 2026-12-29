use super::*;

/// `count` filler records in `filler-model`. The model differs from
/// `test-model`, so no query for the versioned position can return them. Every
/// filler has a distinct logical position, so last-wins dedup keeps all of them.
pub(super) fn fillers(count: usize) -> Vec<VectorPayloadInput> {
    (0..count)
        .map(|i| VectorPayloadInput {
            item_id: format!("filler-{i}"),
            vector_index: 0,
            payload: VectorPayload::from_engram(&Engram::new(i as u64 + 1, 0, 0, 0)),
            model_id: "filler-model".to_string(),
            model_version: "1".to_string(),
            filed_at_ms: FILED_AT,
        })
        .collect()
}

/// The pre-publish state of the back-pressure path, asserted before
/// `publish_resident_index`. The flush has already merged v2 into the resident
/// snapshot, so one live slot holds v2 and the v2 probe finds it at distance 0.
/// Without the flush the snapshot would still show only v1 (model_version "1").
pub(super) fn assert_flushed_revision_before_publish(store: &VectorStore) {
    let live = live_versioned_slots(store);
    assert_eq!(
        live.len(),
        1,
        "before publish: exactly one live slot must hold versioned/test-model; live slots: {live:?}"
    );
    assert_eq!(
        live[0].3, "2",
        "before publish: the live slot must hold model_version \"2\"; live slots: {live:?}"
    );

    let at_v2 = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
        .expect("find at v2 payload");
    assert_eq!(
        at_v2.len(),
        1,
        "before publish: query at the v2 payload must return 1 hit; got {} hits: {at_v2:?}",
        at_v2.len()
    );
    assert_eq!(at_v2[0].item_id, "versioned");
    assert_eq!(at_v2[0].distance, 0);
}

