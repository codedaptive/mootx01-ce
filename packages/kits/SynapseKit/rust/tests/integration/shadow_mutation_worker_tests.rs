//! The shadow mutation boundary beside the real commit worker: an idle
//! subscribed worker never refuses a boundary, and a change committed after
//! the boundary still reaches the resident snapshot; a worker held before
//! admission is refused while a boundary is open, makes no row call during it,
//! and installs its foreign change after release.
//!
//! Integration group (decision 281): both tests wait on the real commit worker
//! and on the clock, so neither is a unit test. The idle test sleeps 80 ms to
//! see the worker settle, waits up to 300 ms for the worker to enter its
//! admission probe, and parks the worker there with a 10 s `recv_timeout`.
//! The refused-worker test waits on the test thread with 10 s `recv_timeout`s
//! for the worker's entry and its refused admission. Both poll the worker's
//! install with `eventually`. Their rig is
//! tests/integration/support/shadow_mutation_rig.rs.
//! R-14 twins: `idleSubscribedWorkerNeverRefusesBoundary` and
//! `workerRefusedDuringBoundaryResumesAfter` in
//! Tests/Integration/SynapseKitIntegrationTests/ShadowMutationTransactionIntegrationTests.swift.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

use crate::support::shadow_mutation_rig::{
    boundary, eventually, inputs, Rig, BACKENDS, MODEL, OTHER_MODEL,
};

/// A settled subscribed worker has no successful admission during the observation window;
/// a boundary opens and a later committed change reaches the resident snapshot.
#[test]
fn idle_subscribed_worker_never_refuses_boundary() {
    struct ReleaseWorker(Sender<()>);
    impl Drop for ReleaseWorker {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_700, 2);
        rig.store.publish_resident_index().expect("drain receipts");
        let settled = rig.tap.len();
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(rig.tap.len(), settled, "{}", rig.case("worker row I/O settled"));

        let admitted = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (entered_tx, entered_rx) = channel();
        let (release_tx, release_rx) = channel();
        let release = ReleaseWorker(release_tx);
        let release_rx = Mutex::new(Some(release_rx));
        rig.store.set_commit_worker_admission_probe_for_testing(Some(Arc::new({
            let admitted = admitted.clone();
            move |is_admitted| {
                if is_admitted {
                    admitted.fetch_add(1, Ordering::SeqCst);
                    if let Some(rx) = release_rx.lock().expect("release lock").take() {
                        let _ = entered_tx.send(());
                        let _ = rx.recv_timeout(Duration::from_secs(10));
                    }
                }
            }
        })));
        let _ = entered_rx.recv_timeout(Duration::from_millis(300));

        let result = boundary(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[OTHER_MODEL], rows)?;
            Ok(())
        });
        assert!(result.is_ok(), "{}: {:?}", rig.case("idle boundary opens"), result);
        assert_eq!(admitted.load(Ordering::SeqCst), 0, "{}", rig.case("no idle worker admission"));
        rig.store.set_commit_worker_admission_probe_for_testing(None);
        drop(release);

        rig.stage_committed(&inputs(MODEL, "after-idle", 1_710, 1));
        assert!(eventually(Duration::from_secs(10), || {
            rig.store.resident_snapshot_for_testing().keys.iter().any(|key| key.item_id == "after-idle-0")
        }), "{}", rig.case("worker installs after idle"));
    }
}

/// A foreign committed change queued before the boundary is not installed by the commit
/// worker while the boundary is open (the worker makes no row call), and is installed by it
/// after release, with no publication failure recorded.
#[test]
fn worker_refused_during_boundary_resumes_after() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_700, 2);
        rig.gate.hold();
        let entered = Arc::new(AtomicBool::new(false));
        let release = Arc::new(Barrier::new(2));
        let (entered_tx, entered_rx) = channel();
        rig.store.set_commit_worker_entry_hold_for_testing(Some(Arc::new({
            let entered = entered.clone();
            let release = release.clone();
            move || {
                if !entered.swap(true, Ordering::SeqCst) {
                    entered_tx.send(()).expect("signal worker entry");
                    release.wait();
                }
            }
        })));
        rig.stage_committed(&inputs(MODEL, "foreign", 1_710, 1));
        rig.gate.release();
        entered_rx.recv_timeout(Duration::from_secs(10)).expect("worker held before admission");
        let (probe_tx, probe_rx) = channel();
        rig.store.set_commit_worker_admission_probe_for_testing(Some(Arc::new(move |admitted| {
            let _ = probe_tx.send(admitted);
        })));
        let resident = |rig: &Rig| {
            rig.store.resident_snapshot_for_testing().keys.iter().any(|key| key.item_id == "foreign-0")
        };
        let mut window = (0, 0);
        boundary(&rig.store, |rows| {
            window.0 = rig.tap.len();
            release.wait();
            assert_eq!(probe_rx.recv_timeout(Duration::from_secs(10)), Ok(false), "{}", rig.case("worker refused"));
            assert!(!resident(&rig), "{}", rig.case("not installed during the boundary"));
            rig.store.begin_shadow_generation_into(&[OTHER_MODEL], rows)?;
            window.1 = rig.tap.len();
            Ok(())
        })
        .expect("boundary commits");
        rig.store.set_commit_worker_entry_hold_for_testing(None);
        rig.store.set_commit_worker_admission_probe_for_testing(None);
        assert_eq!(rig.tap.worker_io_between(window.0, window.1), 0, "{}", rig.case("worker made no row call"));
        assert!(eventually(Duration::from_secs(10), || resident(&rig)), "{}", rig.case("worker installs after"));
        rig.store.publish_resident_index().expect("no publication failure recorded");
        assert_eq!(rig.top(MODEL, 1_710), Some(("foreign-0".to_string(), 0, 0)), "{}", rig.case("served"));
    }
}
