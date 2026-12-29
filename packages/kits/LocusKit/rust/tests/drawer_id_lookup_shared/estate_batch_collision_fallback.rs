// codechi:test rit
//! The Estate's batch collision fallback reads through a custom store and returns its error.
//!
//! One behaviour's tests with the counting store only they use, so this file runs past 150 lines.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use locus_kit::container_fingerprint_store::RoomLevelEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::HydrationLevel;
use locus_kit::manifest::ManifestValues;
use persistence_kit::storage::Storage;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, Backend, Lookup, lookup, tid, strings, sorted, Checks, UPPER_BODY, LOWER_BODY, plant_upper_text, plant_lower_text, native_pair};

/// A DrawerStore that forwards to the store beneath it and counts the reads the Estate makes through it. It
/// can fail `get_drawer`, to exercise a failing single-id read. Rust-only: the trait is a shape Swift's
/// concrete store does not need, so the wrapper exists to observe the Estate, not to mirror Swift.
struct CountingStore {
    inner: Arc<dyn DrawerStore>,
    fail_get_drawer: bool,
    get_drawer_calls: Mutex<Vec<String>>,
    get_drawers_calls: AtomicUsize,
    storage_calls: AtomicUsize,
}

impl CountingStore {
    fn new(inner: Arc<dyn DrawerStore>, fail_get_drawer: bool) -> Self {
        Self {
            inner,
            fail_get_drawer,
            get_drawer_calls: Mutex::new(Vec::new()),
            get_drawers_calls: AtomicUsize::new(0),
            storage_calls: AtomicUsize::new(0),
        }
    }

    /// Zeroes every counter and clears the single-id log, so a leg counts only its own reads.
    fn reset_counts(&self) {
        self.get_drawer_calls.lock().expect("call log").clear();
        self.get_drawers_calls.store(0, Ordering::SeqCst);
        self.storage_calls.store(0, Ordering::SeqCst);
    }
}

impl DrawerStore for CountingStore {
    fn storage(&self) -> Option<Arc<dyn Storage>> {
        self.storage_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.storage()
    }
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        self.inner.read_manifest()
    }
    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.inner.set_meta(key, value)
    }
    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        self.inner.get_meta(key)
    }
    fn resolve_node_names(&self, parent_node_ids: &[String]) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        self.inner.resolve_node_names(parent_node_ids)
    }
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.inner.all_drawers()
    }
    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        self.inner.room_level_fingerprints()
    }
    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        self.inner.rebuild_container_fingerprints(now)
    }
    fn get_drawer(&self, id: &str) -> Result<Option<Drawer>, LocusKitError> {
        self.get_drawer_calls.lock().expect("call log").push(id.to_string());
        if self.fail_get_drawer {
            return Err(LocusKitError::DatabaseUnavailable("injected get_drawer failure".into()));
        }
        self.inner.get_drawer(id)
    }
    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<Drawer>, LocusKitError> {
        self.get_drawers_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.get_drawers(ids)
    }
    fn get_drawers_at(&self, ids: &[String], hydration_level: HydrationLevel) -> Result<Vec<Drawer>, LocusKitError> {
        self.inner.get_drawers_at(ids, hydration_level)
    }
}

/// The Estate opened over a counting wrapper of `h`'s store, with the counters reset after the open.
fn counting_estate(h: &Lookup, fail_get_drawer: bool) -> (Estate, Arc<CountingStore>) {
    let counting = Arc::new(CountingStore::new(h.store.clone(), fail_get_drawer));
    let estate = Estate::open(counting.clone(), OwnerCredentials::new("owner"))
        .expect("open the estate over the counting store");
    counting.reset_counts();
    (estate, counting)
}

/// When a native-UUID copy and a lowercase TEXT copy decode to one id, the Estate's batch read resolves each
/// colliding caller text once through `get_drawer`, however often that text repeats, and reads no storage
/// handle. A missing id is not affected. Without a collision the batch read serves the request alone.
#[test]
fn estate_batch_collision_fallback_uses_custom_store() {
    let mut checks = Checks::default();
    let missing = tid("absent-drawer");

    let h = native_pair(true);
    let (estate, counting) = counting_estate(&h, false);
    let got = estate.get_drawers(&[VECTOR_UPPER, VECTOR_LOWER, VECTOR_UPPER, missing.as_str()]);
    checks.check(got.is_ok(), "collision: the batch reads without error".into());
    let contents: Vec<String> = got.unwrap_or_default().into_iter().map(|d| d.content).collect();
    checks.check(contents == strings(&[UPPER_BODY, LOWER_BODY, UPPER_BODY]),
                 format!("collision: caller order and repeats are kept, got {contents:?}"));
    checks.check(counting.get_drawers_calls.load(Ordering::SeqCst) == 1, "collision: the batch read runs once".into());
    let mut single = counting.get_drawer_calls.lock().expect("call log").clone();
    single.sort();
    checks.check(single == sorted(&[VECTOR_UPPER, VECTOR_LOWER]),
                 format!("collision: get_drawer runs once for each affected caller text, got {single:?}"));
    checks.check(counting.storage_calls.load(Ordering::SeqCst) == 0,
                 "collision: the storage handle is not read, so no raw storage bypass".into());

    let h = lookup(Backend::InMemory);
    plant_upper_text(&h);
    plant_lower_text(&h);
    let (estate, counting) = counting_estate(&h, false);
    let got = estate.get_drawers(&[VECTOR_UPPER, VECTOR_LOWER, VECTOR_UPPER, missing.as_str()]);
    checks.check(got.is_ok(), "unambiguous: the batch reads without error".into());
    let contents: Vec<String> = got.unwrap_or_default().into_iter().map(|d| d.content).collect();
    checks.check(contents == strings(&[UPPER_BODY, LOWER_BODY, UPPER_BODY]),
                 format!("unambiguous: caller order and repeats are kept, got {contents:?}"));
    checks.check(counting.get_drawers_calls.load(Ordering::SeqCst) == 1, "unambiguous: the batch read runs once".into());
    checks.check(counting.get_drawer_calls.lock().expect("call log").is_empty(),
                 "unambiguous: no single-id read runs when no ids collide".into());
    checks.finish("estate_batch_collision_fallback_uses_custom_store");
}

/// A failing single-id read on the collision fallback fails the Estate's batch read: the error reaches the
/// caller, not an empty or partial result.
#[test]
fn estate_batch_collision_fallback_propagates_error() {
    let mut checks = Checks::default();
    let h = native_pair(true);
    let (estate, _counting) = counting_estate(&h, true);
    let got = estate.get_drawers(&[VECTOR_UPPER, VECTOR_LOWER, VECTOR_UPPER]);
    checks.check(got.is_err(), format!("the failing get_drawer makes the batch an error, got {:?}", got.as_ref().map(|d| d.len())));
    if let Err(error) = &got {
        checks.check(format!("{error:?}").contains("injected get_drawer failure"),
                     format!("the error carries the get_drawer failure, got {error:?}"));
    }
    checks.finish("estate_batch_collision_fallback_propagates_error");
}
