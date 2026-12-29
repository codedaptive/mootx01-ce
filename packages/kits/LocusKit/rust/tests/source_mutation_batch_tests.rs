// codechi:test rit
//! The source-mutation observer's session is finished once per source
//! transaction, and once for a whole `capture_batch`, never once per drawer
//! row: the derived-signal fold it feeds then costs one pass per batch, not
//! one per drawer (LOCUSKIT_SPEC source-mutation observer). Each `finish`
//! below is recorded as one call carrying the drawer ids its session
//! observed.

use std::sync::{Arc, Mutex};

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::error::StorageResult;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowStore, Storage, StorageRow, TypedValue};
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

fn frame(content: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
    f.wing = Some("batch".to_string());
    f
}

/// Records the inserted or updated drawer ids it observes; `finish` appends
/// them to `calls` as one call.
struct RecordingSession { calls: Arc<Mutex<Vec<Vec<String>>>>, ids: Mutex<Vec<String>> }
impl SourceMutationSession for RecordingSession {
    fn observe(&self, _before: Option<&StorageRow>, after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        if let Some(TypedValue::Text(id)) = after.and_then(|row| row.get("id")) { self.ids.lock().unwrap().push(id.clone()); }
        Ok(())
    }
    fn finish(&self, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        self.calls.lock().unwrap().push(std::mem::take(&mut *self.ids.lock().unwrap()));
        Ok(())
    }
}
struct RecordingObserver { calls: Arc<Mutex<Vec<Vec<String>>>> }
impl SourceMutationObserver for RecordingObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        Arc::new(RecordingSession { calls: self.calls.clone(), ids: Mutex::new(Vec::new()) })
    }
}

/// An estate over shared storage with an observer that records each call's
/// drawer ids.
fn observed_estate() -> (Estate, Arc<Mutex<Vec<Vec<String>>>>) {
    let storage = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let store = Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).expect("store"));
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None).expect("estate");
    let calls: Arc<Mutex<Vec<Vec<String>>>> = Arc::default();
    let backing: Arc<dyn Storage> = storage;
    assert!(estate.install_source_mutation_observer(&backing, Arc::new(RecordingObserver { calls: calls.clone() })));
    (estate, calls)
}

#[test]
fn capture_batch_hands_the_observer_every_drawer_in_one_call() {
    let (estate, calls) = observed_estate();
    let frames: Vec<_> = (0..250).map(|i| frame(&format!("batch drawer {i}"))).collect();
    let drawers = estate.capture_batch(frames, NOW).expect("batch");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "one observer call for a 250-drawer batch");
    assert_eq!(calls[0], drawers.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), "every drawer, in write order");
}

#[test]
fn a_single_capture_is_the_one_element_case() {
    let (estate, calls) = observed_estate();
    let drawer = estate.capture(frame("one drawer"), NOW).expect("capture");
    assert_eq!(*calls.lock().unwrap(), vec![vec![drawer.id]]);
}
