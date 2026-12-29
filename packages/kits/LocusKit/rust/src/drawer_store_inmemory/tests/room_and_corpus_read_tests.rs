// codechi:test rit
//! Room-level fingerprints, bounded drawer reads and the active training-corpus id read.
use super::*;

// -----------------------------------------------------------------
// room_level_fingerprints + all_drawers_bounded accessors
// -----------------------------------------------------------------

#[test]
fn room_level_fingerprints_reads_container_aggregate() {
    // Seed the container_fingerprints aggregate through a
    // ContainerFingerprintStore over the SAME storage the DrawerStoreCore
    // wraps, then read it back through the DrawerStore accessor. Proves the
    // accessor reads the maintained aggregate rather than a separate table.
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store =
        DrawerStoreCore::open_over(Arc::clone(&storage) as Arc<dyn Storage>, NOW, None, false)
            .unwrap();
    let fp_store =
        ContainerFingerprintStore::new(Arc::clone(&storage) as Arc<dyn Storage>).unwrap();
    fp_store.or_in("study", "notes", 0b0011, 0b0100, 0, NOW).unwrap();
    fp_store.or_in("study", "drafts", 0b1000, 0, 0, NOW).unwrap();

    let mut entries = store.room_level_fingerprints().unwrap();
    entries.sort_by(|a, b| a.room.cmp(&b.room));
    assert_eq!(entries.len(), 2, "two room-level containers, no wing rollup");
    assert_eq!(entries[0].room, "drafts");
    assert_eq!(entries[0].fingerprint.adjective, 0b1000);
    assert_eq!(entries[1].room, "notes");
    assert_eq!(entries[1].fingerprint.adjective, 0b0011);
    assert_eq!(entries[1].fingerprint.operational, 0b0100);
}

#[test]
fn room_level_fingerprints_empty_on_fresh_estate() {
    let store = open_store();
    assert!(store.room_level_fingerprints().unwrap().is_empty());
}

#[test]
fn all_drawers_bounded_caps_and_reads_full_on_none() {
    let store = open_store();
    for i in 0..5 {
        let d = sample_drawer(&format!("d{i}"), "w", "r", "c");
        store.add_drawer(&d, NOW + i).unwrap();
    }
    assert_eq!(store.all_drawers_bounded(Some(2)).unwrap().len(), 2);
    assert_eq!(store.all_drawers_bounded(None).unwrap().len(), 5);
}

#[test]
fn active_corpus_ids_filter_before_deterministic_limit() {
    let store = open_store();
    let mut empty = sample_drawer("empty", "w", "r", "placeholder");
    empty.filed_at = 1;
    let mut dataset = sample_drawer("dataset", "w", "r", "dataset");
    dataset.filed_at = 2;
    dataset.operational_bitmap = (crate::drawer_operational::ContentKind::Dataset as i64) << 6;
    let mut tombstoned = sample_drawer("tombstoned", "w", "r", "removed");
    tombstoned.filed_at = 3;
    tombstoned.tombstoned_at = Some(4);
    let mut beta = sample_drawer("beta", "w", "r", "beta");
    beta.filed_at = 10;
    let mut alpha = sample_drawer("alpha", "w", "r", "alpha");
    alpha.filed_at = 10;
    let mut gamma = sample_drawer("gamma", "w", "r", "gamma");
    gamma.filed_at = 10;
    for drawer in [&empty, &dataset, &tombstoned, &beta, &alpha, &gamma] {
        store.add_drawer(drawer, NOW).unwrap();
    }
    let mut empty_content = BTreeMap::new();
    empty_content.insert("content".to_string(), TypedValue::Text(String::new()));
    store
        .storage()
        .row_store()
        .update(
            T_DRAWERS,
            empty_content,
            &StoragePredicate::Eq(
                Column::new(T_DRAWERS, "id"),
                TypedValue::Text(tid("empty")),
            ),
        )
        .unwrap();

    assert_eq!(
        store.active_corpus_content_ids_limited(2).unwrap(),
        vec![tid("alpha"), tid("beta")]
    );
}

/// The training-corpus ID read orders by filedAt, not eventTime. The
/// fixture files the rows in the order early, middle, late while their
/// event times run middle, late, early, so an eventTime sort would
/// return middle, late, early.
#[test]
fn active_corpus_ids_follow_filed_at_not_event_time() {
    let store = open_store();
    let mut early = sample_drawer("early", "w", "r", "zulu");
    early.filed_at = 10;
    early.event_time = 300;
    let mut middle = sample_drawer("middle", "w", "r", "yankee");
    middle.filed_at = 20;
    middle.event_time = 100;
    let mut late = sample_drawer("late", "w", "r", "xray");
    late.filed_at = 30;
    late.event_time = 200;
    for drawer in [&late, &early, &middle] {
        store.add_drawer(drawer, NOW).unwrap();
    }

    assert_eq!(
        store.active_corpus_content_ids_limited(3).unwrap(),
        vec![tid("early"), tid("middle"), tid("late")]
    );
}
