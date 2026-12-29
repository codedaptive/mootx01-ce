// codechi:test rit
use corpus_kit_providers::RoomTopicStore;
use std::sync::atomic::AtomicBool;

use super::support::*;

// ── T6: room build resume ──────────────────────────────────────────────────

/// T6. A completed room build resumes the orphan it found. It publishes the
/// orphan's generation G (serving G, not G + 1) and ends the building shadow.
#[test]
fn t6_room_build_resumes_orphan() {
    let fixture = fixture();
    let model = RoomTopicStore::model_id(&fixture.room_id).expect("room model id");
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    publish_first_generation(&RoomTopicStore::new(storage.clone(), vectors.clone()), &fixture);
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "setup: the first room build publishes generation 1"
    );
    let orphan = seed_orphan(&vectors, &model);
    assert_eq!(orphan, 2, "setup: the orphan is at the serving generation + 1");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let store = RoomTopicStore::new(storage.clone(), vectors.clone());
    let report = store
        .build(
            &fixture.room_id,
            MEMBERSHIP,
            &fixture.documents(),
            &fixture.options(),
            NOW_MILLIS,
            || Ok(true),
            &AtomicBool::new(false),
        )
        .expect("resumed room build");
    assert!(report.completed, "setup: the resumed room build completes: {report:?}");

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(&model),
        "B-30: a completed room build ends the building shadow of its model; building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        orphan,
        "B-30: a completed room build that found the orphan at G publishes G, not G + 1"
    );
}
