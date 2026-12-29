// codechi:test rit
//! Submission stamps are one storage-instance sequence, independent of opener or mount.
//! Live test-owned leases keep workers off both streams; observations claim real public jobs.
use corpus_kit::{Corpus, CorpusContentEngine, EmbeddingModelConfig, ContentIndexJob, CorpusContentChange};
use persistence_kit::{Storage, SqliteStorage, EstateConfiguration, BackendConfiguration};
use queuekit::{QueueBackend, StreamId, Job};
use queuekit::drain_lease::DrainLease;
use queuekit::persistencekit::PersistenceKitBackend;
use std::sync::{Arc, Barrier};
use std::path::PathBuf;
use uuid::Uuid;
const NOW: i64 = 1_000_000;
struct Fixture { dir: PathBuf, storage: Arc<dyn Storage>, leases: Vec<DrainLease> }
impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("corpus-queue-clock-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: dir.join("estate.sqlite3").to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
        let leases = ["encode", "import"].into_iter().map(|stream| {
            let lease = DrainLease::new(&dir, stream, format!("pid-{}-clock-test", std::process::id()));
            // A future heartbeat excludes background drainers without sleeps or a timing race.
            assert!(lease.try_acquire(1e20));
            lease
        }).collect();
        Self { dir, storage, leases }
    }
    fn corpus(&self) -> Arc<Corpus> { Arc::new(Corpus::open(self.storage.clone(), EmbeddingModelConfig::Deterministic).unwrap()) }
    fn engine(&self) -> Arc<CorpusContentEngine> { Arc::new(CorpusContentEngine::standalone_on(self.storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap()) }
    fn take(&self, stream: &str) -> Vec<Job> {
        let storage = Arc::new(SqliteStorage::new(self.storage.configuration().queue_sibling("queue.sqlite").unwrap()).unwrap());
        // A fresh instance reads only the tables declared on it: open QueueKit's schema first.
        PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
        let backend = PersistenceKitBackend::new(storage);
        backend.drain_available_for_stream(&StreamId(stream.into()), 100).unwrap().into_iter().map(|(job, _)| job).collect()
    }
}
impl Drop for Fixture { fn drop(&mut self) { for lease in &self.leases { lease.release(); } let _ = std::fs::remove_dir_all(&self.dir); } }
fn job(id: &str) -> ContentIndexJob { ContentIndexJob::from_change(&CorpusContentChange::Remove { id: id.into(), revision: 1 }, None) }
fn stamp(job: &Job) -> (i64, i32, i32) { (job.submitted_at.physical_time, job.submitted_at.logical_count, job.submitted_at.node_id) }
fn ordered(jobs: &[Job], count: usize) {
    assert_eq!(jobs.len(), count, "every submitted job must be observable");
    let stamps: Vec<_> = jobs.iter().map(stamp).collect();
    let mut unique = stamps.clone(); unique.sort(); unique.dedup();
    assert_eq!(unique.len(), count, "submitted_at stamps must be distinct: {stamps:?}");
    assert!(stamps.windows(2).all(|w| w[0] < w[1]), "submitted_at must increase: {stamps:?}");
}
#[test]
fn corpus_remount_keeps_submission_clock() {
    let f = Fixture::new(); let c = f.corpus();
    c.enqueue_ingest("alpha", "a", NOW).unwrap();
    let mut jobs = f.take("encode");
    c.drop_ingest_queue();
    c.enqueue_ingest("beta", "b", NOW).unwrap();
    jobs.extend(f.take("encode")); c.drop_ingest_queue();
    ordered(&jobs, 2);
}
#[test]
fn corpus_and_engine_share_encode_clock() {
    let f = Fixture::new(); let c = f.corpus(); let e = f.engine();
    c.enqueue_ingest("alpha", "a", NOW).unwrap();
    e.enqueue_change(&job("b"), NOW).unwrap();
    let jobs = f.take("encode"); c.drop_ingest_queue(); e.drop_ingest_queue();
    ordered(&jobs, 2);
}
#[test]
fn concurrent_corpus_submissions_are_distinct() { concurrent(false); }
#[test]
fn concurrent_mixed_opener_submissions_are_distinct() { concurrent(true); }
fn concurrent(mixed: bool) {
    let f = Fixture::new(); let c = f.corpus(); let e = f.engine();
    c.mount_ingest_queue().unwrap(); e.mount_ingest_queue().unwrap();
    let barrier = Arc::new(Barrier::new(4));
    std::thread::scope(|scope| { for i in 0..4 { let c = c.clone(); let e = e.clone(); let b = barrier.clone(); scope.spawn(move || { b.wait(); if mixed && i % 2 == 1 { e.enqueue_change(&job(&format!("e{i}")), NOW).unwrap(); } else { c.enqueue_ingest("alpha", &format!("c{i}"), NOW).unwrap(); } }); } });
    let jobs = f.take("encode"); c.drop_ingest_queue(); e.drop_ingest_queue(); ordered(&jobs, 4);
}
#[test]
fn batches_across_streams_and_openers_share_order() {
    let f = Fixture::new(); let c = f.corpus(); let e = f.engine();
    let items = |prefix: &str| (0..2).map(|i| ("alpha".into(), format!("{prefix}{i}"), NOW)).collect::<Vec<_>>();
    let mut jobs = Vec::new();
    for _ in 0..2 {
        c.enqueue_ingest_batch(&items("c")).unwrap(); jobs.extend(f.take("encode"));
        c.enqueue_ingest_batch_import(&items("i")).unwrap(); jobs.extend(f.take("import"));
        e.enqueue_change_batch(&[(job("e0"), NOW), (job("e1"), NOW)]).unwrap(); jobs.extend(f.take("encode"));
    }
    c.drop_ingest_queue(); e.drop_ingest_queue(); ordered(&jobs, 12);
}
