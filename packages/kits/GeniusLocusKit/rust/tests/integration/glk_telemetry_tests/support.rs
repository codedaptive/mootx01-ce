//! Shared setup for the telemetry suites: the serialisation lock over the
//! Intellectus singleton, the capturing sink and the in-memory estate helpers.

use std::sync::{Arc, Mutex, OnceLock};

use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{StatSample, StatsSink};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

// MARK: - Process-wide serialisation lock

/// All tests that touch the Intellectus singleton acquire this lock. It is one
/// exclusive `Mutex<()>`, and every caller takes it exclusively: the Rust port
/// has no shared mode. The blocking `Mutex` parks the calling thread, where the
/// Swift `withIntellectusLock()` suspends the task.
/// The Swift lock (`Tests/GeniusLocusKitTestSupport/IntellectusTestMutex.swift`) is a
/// reader/writer lock: emit-only tests take it shared and run together, and
/// writers take it exclusive. The two locks guard the same singleton but do
/// not share a state machine, so this lock is not a mirror of the Swift one.
/// Poison-error recovery via `into_inner()` ensures subsequent tests run
/// even if a previous test panicked while holding the lock.
static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub(super) fn global_lock() -> std::sync::MutexGuard<'static, ()> {
    let mutex = GLOBAL_LOCK.get_or_init(|| Mutex::new(()));
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poison) => poison.into_inner(),
    }
}

// MARK: - Helpers: capturing sink

/// Records the StatSamples emitted on the thread that created it. Thread-safe
/// via Mutex. The sink is process-global and other test files in this binary
/// provision and open estates in parallel (`GLOBAL_LOCK` only serializes the
/// tests in this module), so samples from other threads are dropped: the
/// coordinator verbs under test emit synchronously on the caller's thread.
/// Mirrors Swift `CapturingSink` in GeniusLocusKitTelemetryTestsSupport.swift
/// except for the thread scoping, which the serialized Swift suite does not
/// need.
pub(super) struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
    owner: std::thread::ThreadId,
}

impl CapturingSink {
    pub(super) fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()), owner: std::thread::current().id() }
    }

    pub(super) fn count(&self) -> usize {
        self.samples.lock().unwrap().len()
    }

    /// Count samples with the given metric name.
    pub(super) fn count_named(&self, name: &str) -> usize {
        self.samples.lock().unwrap().iter()
            .filter(|s| matches!(s, StatSample::Metric { name: n, .. } if n == name))
            .count()
    }

    /// Return the samples with the given metric name whose `estate_id` tag
    /// names `handle`'s estate: the ones this test's own estate emitted, not
    /// the ones concurrent tests in other files emit into the same
    /// process-wide sink (see ISOLATION STRATEGY).
    pub(super) fn named_for(&self, name: &str, handle: &EstateHandle) -> Vec<StatSample> {
        let estate_id = estate_id_of(handle);
        self.samples.lock().unwrap().iter()
            .filter(|s| matches!(s, StatSample::Metric { name: n, tags, .. }
                if n == name && tags.get("estate_id") == Some(&estate_id)))
            .cloned()
            .collect()
    }
}

/// The `estate_id` tag value GLK writes for `handle`: the estate UUID in
/// its hyphenated lowercase form, as the coordinator's `uuid_to_str` spells it.
fn estate_id_of(handle: &EstateHandle) -> String {
    Uuid::from_bytes(handle.estate_uuid).to_string()
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        if std::thread::current().id() == self.owner {
            self.samples.lock().unwrap().push(sample);
        }
    }
}

// MARK: - Storage helpers

const NOW: i64 = 1_700_000_000;

/// Create a paired (DrawerStore, Storage) from a single InMemoryStorage so
/// one in-memory instance backs both the LocusKit estate and the sub-stores.
/// Mirrors the Swift `makeStorage()` helper in the test suite. The
/// classifier's token is taken first, before the store opens on the storage.
pub(super) fn make_stores() -> (
    genius_locus_kit::NewEstateDatabase,
    Arc<dyn DrawerStore>,
    Arc<dyn Storage>,
) {
    use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    (new_database, store as Arc<dyn DrawerStore>, storage as Arc<dyn Storage>)
}

pub(super) fn test_owner() -> OwnerCredentials {
    OwnerCredentials {
        owner_identifier: "test-owner".to_string(),
    }
}

pub(super) fn locus_only_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::LocusOnly,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "Test".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}
