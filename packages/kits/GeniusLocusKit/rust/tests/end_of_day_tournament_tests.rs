// codechi:test rit
// end_of_day_tournament_tests.rs — the end-of-day tournament folds two
// traces recalled in the same minute into one contest and two rating rows,
// and its window ends at `now`'s full millisecond (traces earlier in the
// tournament's own second take part).

use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::recall_trace_item::RecallTraceItem;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

/// 2023-11-14T22:13:20Z — the tournament clock, in epoch seconds.
const NOW_SECS: i64 = 1_700_000_000;

#[test]
fn non_current_stamp_tournament_writes_no_rating() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit::coordinator::EstateKind;
    use genius_locus_kit::estate_format::{EstateFormatError, MigrationRequiredCause};
    use genius_locus_kit::VerbDispatchError;
    use persistence_kit::Storage;

    for locus_only in [false, true] {
        let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        let backing: Arc<dyn Storage> = storage.clone();
        let store: Arc<dyn DrawerStore> =
            Arc::new(InMemoryDrawerStore::with_storage(storage, NOW_SECS, None).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("owner-tournament-tests"), 0, 100).unwrap();
        let winner = Uuid::new_v4().to_string();
        let loser = Uuid::new_v4().to_string();
        let traces = [
            RecallTraceItem::new(Uuid::new_v4().to_string(), winner.clone(), "2023-11-14T22:10:05Z", None, 0),
            RecallTraceItem::new(Uuid::new_v4().to_string(), loser.clone(), "2023-11-14T22:10:40Z", None, 0),
        ];
        coord.insert_recall_traces_at(&handle, &traces, NOW_SECS * 1000).unwrap();
        EstateFormatStore::new(Arc::clone(&backing)).stamp(EstateFormatVersion::V1_8, NOW_SECS * 1000).unwrap();
        if locus_only {
            coord.wire_substores(&handle, EstateKind::LocusOnly, Arc::clone(&backing), default_ensemble(), NOW_SECS * 1000).unwrap();
        }
        let ratings = || (
            backing.current_schema_version_for("GLKRecallRatings").unwrap(),
            backing.row_store().count("recall_ratings", None).unwrap(),
        );
        let before = ratings();
        assert_eq!(
            coord.end_of_day_tournament(&handle, NOW_SECS * 1000),
            Err(VerbDispatchError::EstateFormat(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::V1_19,
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_8,
                    required: EstateFormatVersion::V1_19,
                },
            })),
            "locus_only={locus_only}"
        );
        assert!(store.recall_ratings(&[&winner, &loser]).unwrap().is_empty());
        assert_eq!(ratings(), before, "locus_only={locus_only}");
    }
}

#[test]
fn frozen_estate_skips_tournament_without_writing_ratings() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW_SECS, None).unwrap());
    let winner = Uuid::new_v4().to_string();
    let loser = Uuid::new_v4().to_string();
    let traces = [
        RecallTraceItem::new(Uuid::new_v4().to_string(), winner.clone(), "2023-11-14T22:10:05Z", None, 0),
        RecallTraceItem::new(Uuid::new_v4().to_string(), loser.clone(), "2023-11-14T22:10:40Z", None, 0),
    ];
    let mut coord = EstateCoordinator::new();
    let seed = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner-tournament-tests"), 0, 100)
        .unwrap();
    coord.insert_recall_traces_at(&seed, &traces, NOW_SECS * 1000).unwrap();
    coord.close(&seed).unwrap();
    let handle = coord
        .open_with_policy(Arc::clone(&store), OwnerCredentials::new("owner-tournament-tests"), 0, 100, false, true)
        .unwrap();
    let report = coord.end_of_day_tournament(&handle, NOW_SECS * 1000).unwrap();
    assert!(store.recall_ratings(&[&winner, &loser]).unwrap().is_empty());
    assert_eq!((report.contests, report.rated_drawers), (0, 0));
}

#[test]
fn two_traces_in_one_minute_make_one_contest_and_two_rating_rows() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW_SECS, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner-tournament-tests"), 0, 100)
        .expect("open estate");
    EstateFormatStore::new(storage).stamp(EstateFormatVersion::CURRENT, NOW_SECS * 1000).unwrap();

    let winner = Uuid::new_v4().to_string();
    let loser = Uuid::new_v4().to_string();
    // Both traces fall in the 22:10 minute, inside the 24h window ending at NOW.
    let traces = [
        RecallTraceItem::new(Uuid::new_v4().to_string(), winner.clone(), "2023-11-14T22:10:05Z", None, 0),
        RecallTraceItem::new(Uuid::new_v4().to_string(), loser.clone(), "2023-11-14T22:10:40Z", None, 0),
    ];
    coord.insert_recall_traces_at(&handle, &traces, NOW_SECS * 1000).expect("seed traces");

    let report = coord
        .end_of_day_tournament(&handle, NOW_SECS * 1000)
        .expect("tournament");
    assert_eq!(report.contests, 1);
    assert_eq!(report.rated_drawers, 2);

    let rows = store
        .recall_ratings(&[winner.as_str(), loser.as_str()])
        .expect("read ratings");
    assert_eq!(rows.len(), 2);
    let winner_row = rows.iter().find(|r| r.drawer_id == winner).expect("winner row");
    let loser_row = rows.iter().find(|r| r.drawer_id == loser).expect("loser row");
    assert!(winner_row.rating > loser_row.rating, "first-listed drawer beats the rest");
    assert_eq!(winner_row.contests, 1);
    assert_eq!(loser_row.contests, 1);
    // The tournament clock in the millisecond form, the text Swift writes for
    // `RecallRating.updatedAt` (LOCUSKIT_SPEC I-7).
    assert_eq!(winner_row.updated_at, "2023-11-14T22:13:20.000Z");
}

/// The tournament window ends at `now`'s full millisecond, as Swift's `Date`
/// window does (LOCUSKIT_SPEC I-7): traces recalled at NOW + 500 ms and
/// NOW + 700 ms are read by a tournament at NOW + 900 ms, in the same second.
/// A bound floored to the second (`...:20.000Z`) would leave both out.
#[test]
fn traces_recalled_earlier_in_the_tournaments_own_second_take_part() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW_SECS, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner-tournament-tests"), 0, 100)
        .expect("open estate");
    EstateFormatStore::new(storage).stamp(EstateFormatVersion::CURRENT, NOW_SECS * 1000).unwrap();
    let traces = [
        RecallTraceItem::new(Uuid::new_v4().to_string(), Uuid::new_v4().to_string(), "2023-11-14T22:13:20.500Z", None, 0),
        RecallTraceItem::new(Uuid::new_v4().to_string(), Uuid::new_v4().to_string(), "2023-11-14T22:13:20.700Z", None, 0),
    ];
    coord.insert_recall_traces_at(&handle, &traces, NOW_SECS * 1000 + 900).expect("seed traces");

    let report = coord
        .end_of_day_tournament(&handle, NOW_SECS * 1000 + 900)
        .expect("tournament");
    assert_eq!(report.contests, 1);
    assert_eq!(report.rated_drawers, 2);
}
