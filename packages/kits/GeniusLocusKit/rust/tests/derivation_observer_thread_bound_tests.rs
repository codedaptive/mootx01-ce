// codechi:test rit
//! The derivation observer runs on a bounded number of threads (contract glk-observer-thread-storm).
//!
//! Kept whole past 300 lines: `run_in_child` names each child test by this module's
//! `module_path!()`, so every gate and its `_child` test must stay in this one module.
//!
//! Drawers and derived-table observers share one process-wide driver thread: the process grows
//! by at most two threads over its baseline however many streams are open, and the driver exits
//! once nothing is registered. The thread-count gate fails if each stream gets its own
//! thread polling until its storage owner drops, rather than sharing the one driver thread.
//! Panic-isolation gates also verify that a stream's callback or cleanup cannot stop the driver.
//!
//! The thread count belongs to the whole process, so the thread-count gate measures in a child.
//! Panic gates also use children so a regression cannot kill the shared binary's observer driver.
//! Each gate re-executes this binary with `GLK_THREAD_BOUND_CHILD=1` and runs only its `_child`
//! test there. Child tests return at once when the variable is absent. The thread-count gate
//! and child names are name-paired with the Swift twin; the panic gates cover Rust's shared driver.

use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use convergence_kit::types::SyncError;
use genius_locus_kit::derivation_sync_storage::{DerivationSyncFailure, DerivationSyncStorage};
use persistence_kit::{*, inmemory::InMemoryStorage};
use uuid::Uuid;

/// The environment switch that enables a gate's isolated child body.
const CHILD_ENV: &str = "GLK_THREAD_BOUND_CHILD";
/// Observer streams opened in V1 on one storage.
const STREAMS: usize = 200;
/// Threads the observer work may add over the baseline: one process-wide driver, nothing per stream.
const ALLOWED_GROWTH: usize = 2;
/// Bound for thread-count convergence, driver exit and panic-isolation delivery, reporting and disconnection checks.
const DRAIN_WAIT: Duration = Duration::from_secs(2);

/// The thread count of this process, read from `/proc/self/task`.
#[cfg(target_os = "linux")]
fn thread_count() -> usize {
    std::fs::read_dir("/proc/self/task").expect("/proc/self/task must be readable").count()
}

/// The thread count of this process, read from `proc_pidinfo(PROC_PIDTASKINFO)` in libSystem.
#[cfg(target_os = "macos")]
fn thread_count() -> usize {
    darwin::thread_count()
}

/// Other platforms: both tests are ignored there, so this is never called.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn thread_count() -> usize {
    unreachable!("the thread-bound gate is ignored on this platform")
}

/// Hand-declared libproc access for macOS, so the test needs no `libc` dependency.
#[cfg(target_os = "macos")]
mod darwin {
    use std::ffi::c_void;

    /// `PROC_PIDTASKINFO` from `<sys/proc_info.h>`: the flavor that fills a `ProcTaskInfo`.
    const PROC_PIDTASKINFO: i32 = 4;

    /// `struct proc_taskinfo` from `<sys/proc_info.h>`, 96 bytes. Only `pti_threadnum` is read;
    /// the other fields keep the C layout so the record is written whole.
    #[repr(C)]
    #[derive(Default)]
    #[allow(dead_code)]
    struct ProcTaskInfo {
        pti_virtual_size: u64,
        pti_resident_size: u64,
        pti_total_user: u64,
        pti_total_system: u64,
        pti_threads_user: u64,
        pti_threads_system: u64,
        pti_policy: i32,
        pti_faults: i32,
        pti_pageins: i32,
        pti_cow_faults: i32,
        pti_messages_sent: i32,
        pti_messages_received: i32,
        pti_syscalls_mach: i32,
        pti_syscalls_unix: i32,
        pti_csw: i32,
        pti_threadnum: i32,
        pti_numrunning: i32,
        pti_priority: i32,
    }

    extern "C" {
        /// libproc's `proc_pidinfo`: fills `buffer` with the `flavor` record of process `pid` and
        /// returns the number of bytes written, or a non-positive value on failure.
        fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut c_void, buffersize: i32) -> i32;
    }

    /// The thread count of this process, from `pti_threadnum`.
    pub fn thread_count() -> usize {
        let mut info = ProcTaskInfo::default();
        let size = i32::try_from(std::mem::size_of::<ProcTaskInfo>()).expect("ProcTaskInfo's size fits an i32");
        let pid = i32::try_from(std::process::id()).expect("a pid fits an i32");
        // SAFETY: `info` is a live, writable `ProcTaskInfo` of exactly `size` bytes, and
        // PROC_PIDTASKINFO writes at most that many bytes into it.
        let written = unsafe { proc_pidinfo(pid, PROC_PIDTASKINFO, 0, &mut info as *mut ProcTaskInfo as *mut c_void, size) };
        assert_eq!(written, size, "proc_pidinfo(PROC_PIDTASKINFO) must return the whole ProcTaskInfo record");
        usize::try_from(info.pti_threadnum).expect("a thread count is not negative")
    }
}

/// Runs the child test `child` of this module in a fresh process of this test binary, and asserts
/// that the child exited 0 and its libtest summary reports exactly one test passed.
fn run_in_child(child: &str) {
    let module = module_path!().split_once("::").map_or(module_path!(), |(_, rest)| rest);
    let name = format!("{module}::{child}");
    let exe = std::env::current_exe().expect("the test binary path must be known");
    let output = std::process::Command::new(exe)
        .args([name.as_str(), "--exact", "--test-threads=1", "--nocapture"])
        .env(CHILD_ENV, "1")
        .output()
        .expect("the child test process must start");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The summary line `test result: ok. 1 passed` is what proves the child ran and passed.
    // "running 1 test" would not: an ignored child prints it and exits 0 with `0 passed; 1 ignored`.
    // A misnamed child (a filter that matches nothing) also exits 0 but prints
    // `test result: ok. 0 passed`, which this check rejects as well. No `--include-ignored` is
    // passed: the one `ignore` on a child is the same `cfg_attr` as on its parent, so a parent that
    // runs never launches an ignored child.
    assert!(
        output.status.success() && stdout.contains("test result: ok. 1 passed"),
        "child test `{name}` must run and pass ({})\n--- child stdout ---\n{stdout}\n--- child stderr ---\n{stderr}",
        output.status
    );
}

/// An in-memory estate with the source and derived tables used by the observer gates.
fn base_storage() -> Arc<dyn Storage> {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let table = |name: &str, cols: Vec<ColumnDeclaration>, key: &str| TableDeclaration::new(name, cols, vec![key.into()]);
    base.open(&SchemaDeclaration::new("DerivationObserverThreadBound", 1, vec![
        table("drawers", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("content"), ColumnDeclaration::int("adjectiveBitmap")], "id"),
        table("kg_facts", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("sourceDrawerID"), ColumnDeclaration::text("payload")], "id"),
    ])).unwrap();
    base
}

/// A fresh gate over an in-memory estate with its source and derived tables open.
fn gate() -> DerivationSyncStorage {
    DerivationSyncStorage::with_source_access(base_storage(), Arc::new(|_, _| Ok(true)))
}

/// Inserts a permitted source drawer, returning its id for a derived fact.
fn insert_source(storage: &dyn Storage) -> String {
    let id = Uuid::new_v4().to_string();
    storage.row_store().insert("drawers", [
        ("id".into(), TypedValue::Text(id.clone())),
        ("content".into(), TypedValue::Text("source".into())),
        ("adjectiveBitmap".into(), TypedValue::Int(0)),
    ].into_iter().collect()).unwrap();
    id
}

/// Inserts one fact whose source is `source_id`, returning the observed row key.
fn insert_fact(storage: &dyn Storage, source_id: &str) -> Uuid {
    let id = Uuid::new_v4();
    storage.row_store().insert("kg_facts", [
        ("id".into(), TypedValue::Text(id.to_string())),
        ("sourceDrawerID".into(), TypedValue::Text(source_id.into())),
        ("payload".into(), TypedValue::Text("permitted fact".into())),
    ].into_iter().collect()).unwrap();
    id
}

/// Updates a source after subscription so its existing facts must be scanned for retraction.
fn trigger_source_scan(storage: &dyn Storage, source_id: &str) {
    let updated = storage.row_store().update("drawers", [
        ("content".into(), TypedValue::Text("changed source".into())),
    ].into_iter().collect(), &StoragePredicate::Eq(
        Column::new("drawers", "id"), TypedValue::Text(source_id.into()),
    )).unwrap();
    assert_eq!(updated, 1, "the source scan trigger must update one drawer");
}

/// All three storage events, the subscription the derivation observers take.
fn all_events() -> BTreeSet<StorageEvent> {
    [StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete].into_iter().collect()
}

/// Opens one observer stream on `kg_facts` through `storage`'s observer.
fn observe_kg_facts(storage: &DerivationSyncStorage) -> Receiver<TableChange> {
    storage.observer().observe("kg_facts", all_events()).expect("observe must open a stream")
}

/// A tick reporter panic must close only its stream, even if abandonment reporting also panics.
/// Runs in a child because the unfixed driver dies process-wide and strands later subscriptions.
#[test]
fn panicking_reporter_ends_only_its_stream() {
    run_in_child("panicking_reporter_ends_only_its_stream_child");
}

/// Exercises a failed source scan, panicking tick and cleanup reporters, existing peers and new streams.
#[test]
fn panicking_reporter_ends_only_its_stream_child() {
    if std::env::var_os(CHILD_ENV).is_none() { return; }
    let base = base_storage();
    let source_id = insert_source(base.as_ref());
    insert_fact(base.as_ref(), &source_id);
    let (reports, failures) = channel();
    let owner = DerivationSyncStorage::with_source_access(base.clone(), Arc::new(|_, _| {
        Err(SyncError::TransportFailure { detail: "source access unavailable".into() })
    })).with_failure_reporter(Arc::new(move |failure| {
        reports.send(failure.clone()).unwrap();
        panic!("intentional stream reporter panic");
    }));
    let failed = observe_kg_facts(&owner);
    let survivor_owner = gate();
    let survivor_source = insert_source(&survivor_owner);
    let survivor = observe_kg_facts(&survivor_owner);
    trigger_source_scan(base.as_ref(), &source_id);
    assert!(matches!(failures.recv_timeout(DRAIN_WAIT),
        Ok(DerivationSyncFailure::RetractionLookupFailed { .. })),
        "the source scan must reach the panicking reporter");

    // Register after the panic is triggered: a stale `running` flag strands this receiver forever.
    let later_owner = gate();
    let later_source = insert_source(&later_owner);
    let later = observe_kg_facts(&later_owner);
    let later_id = insert_fact(&later_owner, &later_source);
    let delivered = later.recv_timeout(DRAIN_WAIT)
        .expect("a new observer must deliver within 2 s after another stream's reporter panics");
    assert_eq!(delivered.row_key, Some(later_id));
    assert_eq!(delivered.event, StorageEvent::Insert);

    let survivor_id = insert_fact(&survivor_owner, &survivor_source);
    assert_eq!(survivor.recv_timeout(DRAIN_WAIT)
        .expect("an existing observer must survive another stream's reporter panic").row_key,
        Some(survivor_id));
    assert!(matches!(failed.recv_timeout(DRAIN_WAIT), Err(RecvTimeoutError::Disconnected)),
        "the panicked stream must disconnect within 2 s instead of staying silent");
    assert!(matches!(failures.recv_timeout(DRAIN_WAIT),
        Ok(DerivationSyncFailure::RetractionAbandoned { attempts: 1, .. })),
        "the panicked stream must attempt abandonment reporting before it ends");
}

/// A panic while a normally ending stream reports abandonment must not stop the shared driver.
#[test]
fn panicking_abandonment_reporter_preserves_driver() {
    run_in_child("panicking_abandonment_reporter_preserves_driver_child");
}

/// Drops an owner with a pending retry, then verifies its panicking cleanup cannot strand a new stream.
#[test]
fn panicking_abandonment_reporter_preserves_driver_child() {
    if std::env::var_os(CHILD_ENV).is_none() { return; }
    let base = base_storage();
    let source_id = insert_source(base.as_ref());
    insert_fact(base.as_ref(), &source_id);
    let (reports, failures) = channel();
    let owner = DerivationSyncStorage::with_source_access(base.clone(), Arc::new(|_, _| {
        Err(SyncError::TransportFailure { detail: "source access unavailable".into() })
    })).with_failure_reporter(Arc::new(move |failure| {
        reports.send(failure.clone()).unwrap();
        if matches!(failure, DerivationSyncFailure::RetractionAbandoned { .. }) {
            panic!("intentional abandonment reporter panic");
        }
    }));
    let failed = observe_kg_facts(&owner);
    trigger_source_scan(base.as_ref(), &source_id);
    assert!(matches!(failures.recv_timeout(DRAIN_WAIT),
        Ok(DerivationSyncFailure::RetractionLookupFailed { .. })),
        "the source scan must leave a pending retry");
    drop(owner);
    let deadline = Instant::now() + DRAIN_WAIT;
    loop {
        let failure = failures.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("owner drop must reach the panicking abandonment reporter within 2 s");
        if matches!(failure, DerivationSyncFailure::RetractionAbandoned { .. }) { break; }
    }
    assert!(matches!(failed.recv_timeout(DRAIN_WAIT), Err(RecvTimeoutError::Disconnected)),
        "the stream ending through panicking cleanup must disconnect within 2 s");
    let later_owner = gate();
    let later_source = insert_source(&later_owner);
    let later = observe_kg_facts(&later_owner);
    let later_id = insert_fact(&later_owner, &later_source);
    assert_eq!(later.recv_timeout(DRAIN_WAIT)
        .expect("the driver must serve a new stream after an abandonment reporter panics").row_key,
        Some(later_id));
}

/// Asserts bounded growth, waiting only for excess threads to exit. `observe()` calls
/// `register_observer` synchronously, including its only spawn; the driver spawns no
/// threads. After the held-stream registrations return (V1/V3), growth is already
/// visible, so accepting the first bounded count cannot hide a later registration spawn.
fn assert_bounded(label: &str, baseline: usize) {
    let deadline = Instant::now() + DRAIN_WAIT;
    let mut count = thread_count();
    while count.saturating_sub(baseline) > ALLOWED_GROWTH && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        count = thread_count();
    }
    let grown = count.saturating_sub(baseline);
    assert!(
        grown <= ALLOWED_GROWTH,
        "{label}: thread count {count}, baseline {baseline}, grown by {grown}; observe() calls must not each own a thread"
    );
}

#[test]
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), ignore = "the thread count is read on Linux and macOS only")]
fn observe_calls_leave_a_bounded_thread_count() {
    run_in_child("observe_calls_leave_a_bounded_thread_count_child");
}

#[test]
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), ignore = "the thread count is read on Linux and macOS only")]
fn observe_calls_leave_a_bounded_thread_count_child() {
    if std::env::var_os(CHILD_ENV).is_none() { return; }
    let baseline = thread_count();

    // V1: 200 observer streams on one storage, every receiver held.
    let owner = gate();
    let mut streams: Vec<Receiver<TableChange>> = Vec::with_capacity(STREAMS);
    for _ in 0..STREAMS { streams.push(observe_kg_facts(&owner)); }
    assert_bounded("V1: 200 streams on one storage, all held", baseline);

    // V2: the receivers are dropped; the owner is still held.
    streams.clear();
    assert_bounded("V2: receivers dropped, owner held", baseline);

    // V3: 50 fresh storages with four streams each; owners and receivers held.
    let mut owners: Vec<DerivationSyncStorage> = Vec::with_capacity(50);
    for _ in 0..50 {
        let storage = gate();
        for _ in 0..4 { streams.push(observe_kg_facts(&storage)); }
        owners.push(storage);
    }
    assert_bounded("V3: 50 storages x 4 streams, all held", baseline);

    // V4: every owner and receiver dropped; the driver must exit within DRAIN_WAIT.
    drop(streams);
    drop(owners);
    drop(owner);
    let deadline = Instant::now() + DRAIN_WAIT;
    let mut count = thread_count();
    while count > baseline && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        count = thread_count();
    }
    assert!(
        count <= baseline,
        "V4: after every owner and receiver dropped, thread count {count} stayed above baseline {baseline} for {DRAIN_WAIT:?}; the observer driver must exit once nothing is registered"
    );
}
