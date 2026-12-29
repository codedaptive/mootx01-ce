// codechi:test rit
//! STORAGE-TX-WRITE-GATE at the capture-batch level, on SQLite. Thread A holds a
//! capture batch's transaction open inside the source-mutation session's
//! `finish`, and thread B, while it is open, adds a tunnel and folds a coverage
//! bit into a container fingerprint (`or_in`) through the same storage. B's
//! writes must not join A's transaction: they survive when A rolls back, and
//! run after it when A commits. Otherwise a rolled-back batch would take B's
//! coverage bit with it, leaving the container's OR fingerprint missing a bit
//! (the unsafe direction).

use locus_kit::container_fingerprint_store::ContainerFingerprintStore;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use locus_kit::tunnel::Tunnel;
use persistence_kit::error::StorageResult;
use persistence_kit::{RowStore, StorageError, StorageRow};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use crate::scratch::ScratchDir;

const NOW: i64 = 1_700_000_000;

/// Holds the batch transaction open in `finish` for up to 1.5 s awaiting B's
/// done event. Completion during that window marks the writes as joined; a
/// timeout alone does not prove where B is waiting. Then fails or commits the batch.
struct HoldingObserver {
    opened: Mutex<Option<mpsc::Sender<()>>>,
    foreign_done: Mutex<Option<mpsc::Receiver<()>>>,
    joined: Arc<AtomicBool>,
    fail: bool,
}

struct HoldingSession {
    opened: Option<mpsc::Sender<()>>,
    foreign_done: Mutex<Option<mpsc::Receiver<()>>>,
    joined: Arc<AtomicBool>,
    fail: bool,
}

impl SourceMutationObserver for HoldingObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        Arc::new(HoldingSession {
            opened: self.opened.lock().unwrap().take(),
            foreign_done: Mutex::new(self.foreign_done.lock().unwrap().take()),
            joined: self.joined.clone(),
            fail: self.fail,
        })
    }
}

impl SourceMutationSession for HoldingSession {
    fn observe(&self, _: Option<&StorageRow>, _: Option<&StorageRow>, _: &Arc<dyn RowStore>, _: i64) -> StorageResult<()> {
        Ok(())
    }
    fn finish(&self, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        if let Some(opened) = &self.opened {
            let _ = opened.send(());
        }
        if let Some(foreign_done) = self.foreign_done.lock().unwrap().take() {
            if foreign_done.recv_timeout(Duration::from_millis(1_500)).is_ok() {
                self.joined.store(true, Ordering::SeqCst);
            }
        }
        if self.fail {
            Err(StorageError::BackendError { underlying: "injected failure".into() })
        } else {
            Ok(())
        }
    }
}

fn frame(i: usize) -> CaptureFrame {
    let mut frame = CaptureFrame::new(
        &format!("batch note {i}"),
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("004"),
        "bilby",
        "minilm-v6",
    );
    frame.wing = Some("w".to_string());
    frame
}

fn run(batch_fails: bool) {
    let scratch = ScratchDir::new("capture-batch-foreign");
    let path = scratch.file("capture_batch_foreign.db");
    let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("test-owner"), None).unwrap();
    let storage = store.storage().expect("sqlite storage");
    let (opened_tx, opened_rx) = mpsc::channel();
    let (foreign_done_tx, foreign_done_rx) = mpsc::channel();
    let joined = Arc::new(AtomicBool::new(false));
    assert!(estate.install_source_mutation_observer(&storage, Arc::new(HoldingObserver {
        opened: Mutex::new(Some(opened_tx)),
        foreign_done: Mutex::new(Some(foreign_done_rx)),
        joined: joined.clone(),
        fail: batch_fails,
    })));

    let batch = {
        let estate = estate.clone();
        thread::spawn(move || estate.capture_batch((0..3).map(frame).collect(), NOW))
    };
    opened_rx.recv().unwrap();
    let coverage_bit: i64 = 1 << 5;
    let b = {
        let (estate, storage) = (estate.clone(), storage.clone());
        thread::spawn(move || {
            let tunnel = Tunnel::new("foreign-tunnel".into(), "other".into(), "a".into(), "other".into(),
                "b".into(), "references".into(), "bilby".into(), NOW);
            estate.add_tunnel(&tunnel).unwrap();
            ContainerFingerprintStore::new(storage).unwrap()
                .or_in("other", "a", coverage_bit, 0, 0, NOW).unwrap();
            let _ = foreign_done_tx.send(());
        })
    };
    let outcome = batch.join().unwrap();
    assert_eq!(outcome.is_err(), batch_fails, "the batch follows its own outcome: {outcome:?}");
    b.join().unwrap();

    assert!(!joined.load(Ordering::SeqCst), "B's writes completed inside A's open batch bracket: they joined it");
    let drawers = storage.row_store().count("drawers", None).unwrap();
    assert_eq!(drawers, if batch_fails { 0 } else { 3 }, "A's drawers follow A's own outcome");
    assert!(store.get_tunnel("foreign-tunnel").unwrap().is_some(), "B's tunnel must persist");
    let fingerprint = ContainerFingerprintStore::new(storage.clone()).unwrap().get("other", "a").unwrap();
    assert_ne!(fingerprint.map(|f| f.adjective).unwrap_or(0) & coverage_bit, 0, "B's coverage bit must persist");
}

#[test]
fn foreign_writes_survive_a_failed_batch() {
    run(true);
}

#[test]
fn foreign_writes_run_after_a_committed_batch() {
    run(false);
}
