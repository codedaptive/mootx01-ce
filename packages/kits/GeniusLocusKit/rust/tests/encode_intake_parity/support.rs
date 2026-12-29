//! Shared setup for the encode-intake parity suites: the filed-date constants
//! and the SQLite estate fixture the write-instant tests read the encode queue
//! through.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::ContentIndexJob;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::storage::Storage;
use persistence_kit::SqliteStorage;
use queuekit::{DrainLease, Job, JobId, PersistenceKitBackend, QueueKit, StreamId};

use crate::encode_intake_support::NOW;
use crate::scratch::ScratchDir;

/// A drawer filed in 2020: the stale filed date a reindex reads from the row.
pub(super) const FILED_2020: i64 = 1_577_836_800_000;
/// A drawer filed in July 2022.
pub(super) const FILED_2022: i64 = 1_656_633_600_000;
/// A reindex write one minute after `NOW`: later than every filed date above.
pub(super) const WRITE_LATER: i64 = NOW + 60_000;

// MARK: - Write instant on the queue stamp

// An encode job's queue stamp (`submitted_at`) is the instant of the write that
// enqueued it. The drawer's filed date is data: the source record carries it and
// the vector files at it. The queue is the estate's SQLite sibling. The encode
// drain lease is held before the estate mounts, so the production worker stands
// down and the test reads the queue through QueueKit's public facade. A test that
// asserts on the drained vector releases the lease, and the production drain takes
// the jobs.

/// A SQLite-backed GLK estate with its encode drain held for queue inspection.
/// `_lease` is acquired before mounting and retained for the fixture's lifetime.
pub(super) struct SqliteEstate {
    pub(super) handle: EstateHandle,
    pub(super) storage: Arc<dyn Storage>,
    _lease: DrainLease,
}

/// A coordinator whose identity keys live under `scratch`. A durable SQLite estate
/// takes its signing custody from that folder, so it must be set before provision.
pub(super) fn new_coordinator(scratch: &ScratchDir) -> EstateCoordinator {
    EstateCoordinator::new().with_identity_folder(scratch.path().join("identity"))
}

/// Provision a SQLite GLK estate in `scratch`. The lease heartbeat is far in the
/// future, so the lease holds for the whole test whatever the wall clock reads.
pub(super) fn provision_sqlite_estate(coord: &mut EstateCoordinator, scratch: &ScratchDir) -> SqliteEstate {
    let lease = DrainLease::new(
        scratch.path(),
        "encode",
        format!("pid-{}-write-instant", std::process::id()),
    );
    assert!(lease.try_acquire(1e20), "the test holds the encode lease before the estate mounts");
    let (handle, storage) = provision_sqlite_backing(coord, scratch);
    SqliteEstate { handle, storage, _lease: lease }
}

/// Provisions the shared SQLite backing without acquiring a competing encode lease.
/// Queue-inspection tests acquire their hold before calling this helper; drain
/// tests leave the production worker free to acquire its lease at mount.
pub(super) fn provision_sqlite_backing(coord: &mut EstateCoordinator, scratch: &ScratchDir) -> (EstateHandle, Arc<dyn Storage>) {
    let path = scratch.file("estate.sqlite");
    let new_database = sqlite_file(std::path::Path::new(&path))
        .expect("classify the estate path")
        .expect("an absent estate file is new");
    let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0)
        .expect("SQLite estate must open");
    let storage = store.storage().expect("a SQLite estate exposes its storage");
    let store: Arc<dyn DrawerStore> = Arc::new(store);
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            OwnerCredentials::new("encode-write-instant"),
            EstateProvisionParams {
                estate_name: "Encode Write Instant".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 1,
                zoom_window_high: 10,
                framework_profile: "KnowledgeWork".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision SQLite GLK estate");
    (handle, storage)
}

/// Up to 1,000 pending encode jobs, claimed through QueueKit's public facade
/// over the estate's queue sibling. Each claim goes straight back to the
/// pending frontier, so a later production drain still takes the same jobs. The
/// drain's `now` feeds queue telemetry only, and the claim does not read it.
pub(super) fn observe_encode_jobs(storage: &dyn Storage) -> Vec<Job> {
    let sibling = storage.configuration().queue_sibling("queue.sqlite").expect("queue sibling");
    let queue_storage = SqliteStorage::new(sibling).expect("open the queue sibling");
    PersistenceKitBackend::open_schema(&queue_storage).expect("open the queue schema");
    let queue = QueueKit::new(PersistenceKitBackend::new(Arc::new(queue_storage)));
    let claimed: Vec<Job> = queue
        .drain_for_stream(&StreamId("encode".to_string()), 1_000, 0.0)
        .expect("drain the encode stream")
        .into_iter()
        .map(|(job, _)| job)
        .collect();
    let ids: Vec<JobId> = claimed.iter().map(|job| job.id.clone()).collect();
    queue.release_jobs(&ids).expect("release the claims");
    claimed
}

/// The drawer a queued encode job names. The payload is the change reference
/// (id, revision, digest), decoded as the drain decodes it.
fn job_content_id(job: &Job) -> String {
    serde_json::from_slice::<ContentIndexJob>(&job.payload)
        .expect("an encode job's payload is a content reference")
        .content_id
}

/// The encode job queued for drawer `id`.
pub(super) fn encode_job_for(estate: &SqliteEstate, id: &str) -> Job {
    observe_encode_jobs(estate.storage.as_ref())
        .into_iter()
        .find(|job| job_content_id(job) == id)
        .expect("the queue holds an encode job for the drawer")
}

/// Collect the estate's unindexed drawers at `write_instant` and enqueue them.
pub(super) fn enqueue_reindex(coord: &mut EstateCoordinator, handle: &EstateHandle, write_instant: i64) {
    let (corpus, jobs) = coord
        .collect_reindex_jobs(handle, write_instant)
        .expect("collect the reindex jobs")
        .expect("corpus registered");
    corpus.enqueue_change_batch(&jobs).expect("enqueue the reindex jobs");
}
