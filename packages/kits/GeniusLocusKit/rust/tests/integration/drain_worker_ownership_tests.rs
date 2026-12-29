//! Dropping a coordinator stops and joins each engine's drain worker on the
//! dropping thread, so the engine is released deterministically even if a
//! drain pass is in flight. Closing an estate first is also safe.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::CorpusKitError;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::WriteMode;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

fn provision() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            Arc::clone(&store),
            Arc::clone(&storage),
            None,
            OwnerCredentials::new("owner-drain-ownership"),
            EstateProvisionParams {
                estate_name: "drain-ownership".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 1,
                zoom_window_high: 10,
                framework_profile: "KnowledgeWork".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle)
}

fn capture(coord: &mut EstateCoordinator, handle: &EstateHandle) {
    let frame = CaptureFrame::new(
        "a capture whose encode job may still be in flight",
        CaptureChannel::Typed,
        "drain-ownership-tests",
        LatticeAnchor::udc("000"),
        "drain-ownership-tests",
        "test-model-v1",
    );
    coord
        .capture_with_mode(handle, frame, NOW, WriteMode::Regular)
        .expect("capture");
}

#[test]
fn releasing_the_coordinator_without_close_stops_the_engines_drain_worker() {
    let (mut coord, handle) = provision();
    capture(&mut coord, &handle);
    let weak = Arc::downgrade(&coord.corpus_for(&handle).expect("engine wired"));
    drop(coord);
    assert!(
        weak.upgrade().is_none(),
        "the engine must be released before dropping the coordinator returns"
    );
}

#[test]
fn dropping_the_coordinator_mid_pass_tears_the_drain_worker_down_before_it_returns() {
    let (mut coord, handle) = provision();
    let engine = coord.corpus_for(&handle).expect("engine wired");
    let weak = Arc::downgrade(&engine);
    let seq = Arc::new(AtomicUsize::new(1));
    let hook_seq = Arc::clone(&seq);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (hook_released_tx, hook_released_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    engine.arm_ingest_failure_hook(Some(Box::new(move |_| {
        if first.swap(false, Ordering::SeqCst) {
            let _ = entered_tx.send(());
            if let Ok(release_rx) = release_rx.lock() {
                let _ = release_rx.recv();
            }
            let s = hook_seq.fetch_add(1, Ordering::SeqCst);
            let _ = hook_released_tx.send(s);
        }
        Err(CorpusKitError::StoreUnavailable(
            "database is locked (test park released)".to_string(),
        ))
    })));
    drop(engine);

    capture(&mut coord, &handle);
    entered_rx.recv().expect("worker entered drain pass");
    let engine = weak.upgrade().expect("worker holds engine");
    let (_, in_flight) = engine.ingest_queue_depth().expect("queue depth");
    drop(engine);
    assert!(in_flight >= 1, "the parked worker must have claimed a job");

    let (done_tx, done_rx) = mpsc::channel();
    let drop_thread = std::thread::spawn(move || {
        drop(coord);
        let s = seq.fetch_add(1, Ordering::SeqCst);
        let _ = done_tx.send(s);
    });

    // This bounded wait picks when the hook is released; on correct code it never
    // decides the result. A drop that does not wait for the worker returns
    // while the hook is still parked, so its done report arrives here. A drop
    // that joins the worker cannot report done before the release, so the wait
    // times out. Either way the release follows, and the counter order and the
    // Weak below decide the result: the drop thread takes its number before it
    // sends done, so when done arrives here the drop took the smaller number.
    // On correct code the order holds whatever the wait's outcome. On broken
    // code a busy machine can delay the drop thread past the wait; it may then
    // take its number after the hook's, so under load the wait can hide the
    // red there, but it never gives a false one: correct code never fails.
    let drop_seq = match done_rx.recv_timeout(Duration::from_millis(250)) {
        Ok(s) => Some(s),
        Err(mpsc::RecvTimeoutError::Timeout) => None,
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("drop thread disconnected"),
    };

    release_tx.send(()).expect("release parked worker");
    let hook_seq = hook_released_rx
        .recv_timeout(Duration::from_secs(60))
        .expect("timed out waiting for parked hook to release");
    let drop_seq = drop_seq.unwrap_or_else(|| {
        done_rx
            .recv_timeout(Duration::from_secs(60))
            .expect("timed out waiting for coordinator drop")
    });
    drop_thread.join().expect("drop thread panicked");
    assert!(
        drop_seq > hook_seq,
        "dropping the coordinator must not return until the parked drain pass has ended"
    );
    assert!(
        weak.upgrade().is_none(),
        "the engine must be released when dropping the coordinator returns"
    );
}

#[test]
fn dropping_the_coordinator_after_close_is_harmless() {
    let (mut coord, handle) = provision();
    let weak = Arc::downgrade(&coord.corpus_for(&handle).expect("engine wired"));
    coord.close(&handle).expect("close");
    drop(coord);
    assert!(weak.upgrade().is_none(), "the closed engine must be released");
}
