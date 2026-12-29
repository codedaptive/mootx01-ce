// codechi:test rit
use corpus_kit_providers::RoomTopicStore;
use std::sync::atomic::AtomicBool;

use super::support::*;

// ── T7: room build abandon ─────────────────────────────────────────────────

/// T7. A room build that returns before it begins its own shadow ends without
/// publishing. Two such returns are checked, each with a fresh orphan: a cohort
/// below the minimum-sources floor, and a stillCurrent that reports the cohort
/// changed. Each must abandon the orphan and leave the serving generation where
/// it was.
/// Also covers the stillCurrent early return, which the Swift twin does not.
#[test]
fn t7_under_floor_room_build_abandons_orphan() {
    let fixture = fixture();
    let model = RoomTopicStore::model_id(&fixture.room_id).expect("room model id");

    // `true`: the cohort is below the floor. `false`: stillCurrent reports changed.
    for below_floor in [true, false] {
        let label = if below_floor { "below the minimum-sources floor" } else { "stillCurrent false" };
        let (config, _scratch) = scratch_configuration();

        let (storage, vectors) = open(&config);
        publish_first_generation(&RoomTopicStore::new(storage.clone(), vectors.clone()), &fixture);
        assert_eq!(
            serving_generation(storage.as_ref(), &model),
            1,
            "setup ({label}): the first room build publishes generation 1"
        );
        let orphan = seed_orphan(&vectors, &model);
        assert_eq!(orphan, 2, "setup ({label}): the orphan is at the serving generation + 1");
        drop(vectors);
        drop(storage);

        let (storage, vectors) = open(&config);
        let store = RoomTopicStore::new(storage.clone(), vectors.clone());
        let documents = fixture.documents();
        let report = if below_floor {
            // Two documents: below minimum_sources (3), refused before any work.
            store.build(
                &fixture.room_id,
                MEMBERSHIP,
                &documents[..2],
                &fixture.options(),
                NOW_MILLIS,
                || Ok(true),
                &AtomicBool::new(false),
            )
        } else {
            store.build(
                &fixture.room_id,
                MEMBERSHIP,
                &documents,
                &fixture.options(),
                NOW_MILLIS,
                || Ok(false),
                &AtomicBool::new(false),
            )
        }
        .expect("refused room build reports");
        let expected_reason = if below_floor { "work_budget_or_floor" } else { "changed_or_cancelled" };
        assert_eq!(
            report.reason.as_deref(),
            Some(expected_reason),
            "setup ({label}): the build returns before it begins a shadow; report = {report:?}"
        );

        let building = vectors
            .building_shadow_generations()
            .expect("list building shadows");
        assert!(
            !building.contains_key(&model),
            "B-30 ({label}): an early-return room build abandons the orphan it owns; \
             building = {building:?}"
        );
        assert_eq!(
            serving_generation(storage.as_ref(), &model),
            1,
            "B-30 ({label}): an unfinished room build leaves the serving generation where it was (S = 1)"
        );
    }
}
