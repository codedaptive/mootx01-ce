// codechi:test rit
use corpus_kit_providers::RoomTopicStore;
use std::sync::atomic::AtomicBool;

use super::support::*;

// ── T10: room build error after resume ─────────────────────────────────────

/// T10. A room build that resumes the orphan and then fails ends the orphan. The
/// first two `still_current` checks pass, so the build resumes G and writes its
/// basis and vectors under it. The third check, the pre-publish recheck, returns
/// an error. The error reaches the caller, the orphan is abandoned, and the serving
/// generation stays at S.
#[test]
fn t10_room_build_throw_after_resume_leaves_no_building_shadow() {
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
    // Check 1 runs before the factorization and check 2 after it, so the build has
    // resumed G and written its rows when check 3 (the pre-publish recheck) errors.
    let mut checks = 0;
    let result = store.build(
        &fixture.room_id,
        MEMBERSHIP,
        &fixture.documents(),
        &fixture.options(),
        NOW_MILLIS,
        || {
            checks += 1;
            if checks <= 2 {
                Ok(true)
            } else {
                Err("forced pre-publish recheck failure".to_string())
            }
        },
        &AtomicBool::new(false),
    );
    assert!(
        result.is_err(),
        "setup: the pre-publish recheck error reaches the caller; result = {result:?}"
    );

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(&model),
        "B-30: a room build that fails after it resumes its orphan ends that shadow; \
         building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "B-30: a failed room build leaves the serving generation where it was (S = 1)"
    );
}
