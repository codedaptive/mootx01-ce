// codechi:test rit
//! The tie read: only admitted, tied, bodyless rows are read, its error propagates, an absent row sorts on held content.
//! `TieReadStore` (a `DrawerStore` fake) and its fixture serve only these tests, so they stay here, not in support.rs.

use std::{collections::BTreeMap, sync::{Arc, Mutex}};

use locus_kit::{adjectives::AdjectiveSensitivity, bitmap_evaluator::BitmapEvaluator,
    container_fingerprint_store::RoomLevelEntry, drawer::Drawer, drawer_operational::CaptureChannel,
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, error::LocusKitError, estate::Estate,
    estate_types::{LatticeAnchor, OwnerCredentials}, filter::{HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame, manifest::ManifestValues};
use persistence_kit::Storage;

use super::support::*;

struct TieReadStore {
    inner: Arc<InMemoryDrawerStore>,
    calls: Mutex<Vec<Vec<String>>>,
    fail: bool,
}

impl DrawerStore for TieReadStore {
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.inner.all_drawers()
    }

    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        self.inner.room_level_fingerprints()
    }

    fn storage(&self) -> Option<Arc<dyn Storage>> {
        self.inner.storage()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.inner.set_meta(key, value)
    }

    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        self.inner.read_manifest()
    }

    fn resolve_node_names(&self, ids: &[String]) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        self.inner.resolve_node_names(ids)
    }

    fn all_drawers_bounded_projected_desc(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        self.inner.all_drawers_bounded_projected_desc(limit)
    }

    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<Drawer>, LocusKitError> {
        self.calls.lock().unwrap().push(ids.iter().map(|id| (*id).to_owned()).collect());
        if self.fail {
            return Err(LocusKitError::DatabaseUnavailable("injected tie read failure".into()));
        }
        self.inner.get_drawers(ids)
    }
}

fn tie_read_fixture(fail: bool) -> (Arc<TieReadStore>, Vec<Drawer>) {
    let inner = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(inner.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let rows = [
        ("zeta", NOW), ("alpha", NOW), ("charlie", NOW + 1),
        ("delta", NOW + 1), ("untied", NOW + 2), ("secret", NOW),
    ].iter().enumerate().map(|(i, (body, time))| {
        let mut frame = CaptureFrame::new(*body, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "test", "embed-v1");
        frame.event_time = Some(*time);
        if i == 5 {
            frame.sensitivity = AdjectiveSensitivity::Secret;
        }
        estate.capture(frame, NOW + 10).unwrap()
    }).collect();
    (Arc::new(TieReadStore { inner, calls: Mutex::new(Vec::new()), fail }), rows)
}

#[test]
fn tie_read_reads_only_admitted_tied_bodyless_rows() {
    let (store, mut rows) = tie_read_fixture(false);
    for i in [0, 1, 4, 5] {
        rows[i].content.clear();
    }
    let mut frame = RecallFrame::new(vec![]);
    frame.ordering = Ordering::ByEventTimeAsc;
    let result = BitmapEvaluator::evaluate_result(&frame, &rows, store.as_ref(), &BTreeMap::new()).unwrap();
    let calls = store.calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1, "one read includes the rows pass and excludes the sensitivity count pass");
    let mut requested = calls[0].clone();
    requested.sort();
    let mut expected = vec![rows[0].id.clone(), rows[1].id.clone()];
    expected.sort();
    assert_eq!(requested, expected);
    assert_eq!(result.withheld_by_sensitivity, 1);
    assert_eq!(result.rows.iter().map(|row| &row.id).collect::<Vec<_>>(),
        vec![&rows[1].id, &rows[0].id, &rows[2].id, &rows[3].id, &rows[4].id]);
    assert!(result.rows[..2].iter().all(|row| row.content.is_empty()));

    store.calls.lock().unwrap().clear();
    frame.ordering = Ordering::ByRoomAsc;
    let result = BitmapEvaluator::evaluate_result(&frame, &rows, store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.withheld_by_sensitivity, 1);
    assert!(store.calls.lock().unwrap().is_empty(), "room ordering must not read bodies");
}

#[test]
fn tie_read_error_propagates() {
    let (store, mut rows) = tie_read_fixture(true);
    rows[0].content.clear();
    rows[1].content.clear();
    let mut frame = RecallFrame::new(vec![]);
    frame.ordering = Ordering::ByEventTimeAsc;
    let error = LocusKitError::DatabaseUnavailable("injected tie read failure".into());
    assert_eq!(BitmapEvaluator::evaluate(&frame, &rows[..2], store.as_ref(), &BTreeMap::new()).unwrap_err(), error);
    assert!(matches!(BitmapEvaluator::evaluate_result(&frame, &rows[..2], store.as_ref(), &BTreeMap::new()),
        Err(LocusKitError::DatabaseUnavailable(message)) if message == "injected tie read failure"));

    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    frame.hydration_level = HydrationLevel::Structured;
    let stream = estate.recall(frame, NOW + 20);
    assert!(stream.degraded_stages().iter().any(|stage| stage == "locus.bitmapEval.failed"),
        "tie read failure must reach recall's degraded stages: {:?}", stream.degraded_stages());
    assert!(stream.collect_all().is_empty());
}

#[test]
fn absent_tied_row_sorts_on_held_content() {
    let inner = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let store = TieReadStore { inner, calls: Mutex::new(Vec::new()), fail: false };
    let rows = [
        Drawer::new("00000000-0000-4000-8000-000000000002", "", "notes", "test", NOW, "embed-v1"),
        Drawer::new("00000000-0000-4000-8000-000000000001", "", "notes", "test", NOW, "embed-v1"),
    ];
    for (ordering, expected) in [
        (Ordering::ByEventTimeAsc, [&rows[1], &rows[0]]),
        (Ordering::ByEventTimeDesc, [&rows[0], &rows[1]]),
    ] {
        let mut frame = RecallFrame::new(vec![]);
        frame.ordering = ordering;
        let result = BitmapEvaluator::evaluate(&frame, &rows, &store, &BTreeMap::new()).unwrap();
        assert_eq!(result.iter().collect::<Vec<_>>(), expected);
    }
    let calls = store.calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|ids| ids.len() == 2 && ids.contains(&rows[0].id) && ids.contains(&rows[1].id)));
}
