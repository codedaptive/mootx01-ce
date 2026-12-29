use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use vault_kit::test_seams::{service_over, CycleStage, MemoryVault, ResidentServiceSeams};
use vault_kit::{ReconcileReport, ResidentClock, VaultResidentConfig, VaultResidentError, VaultResidentService};

pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn service(files: &MemoryVault) -> Arc<VaultResidentService> {
    service_with(files, VaultResidentConfig { poll_interval_seconds: 3600, estate_poll_seconds: 3600 })
}

fn service_with(files: &MemoryVault, config: VaultResidentConfig) -> Arc<VaultResidentService> {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator
        .open(store, OwnerCredentials::new("resident-service-test"), 0, 100)
        .unwrap();
    let clock: ResidentClock = Arc::new(|| NOW);
    Arc::new(service_over(
        files,
        Arc::new(Mutex::new(coordinator)),
        handle,
        config,
        clock,
    ))
}

#[test]
fn zero_vault_poll_interval_fails_start_and_remains_stopped() {
    let service = service_with(
        &MemoryVault::new(),
        VaultResidentConfig { poll_interval_seconds: 0, estate_poll_seconds: 3600 },
    );
    assert_eq!(
        service.start(),
        Err(VaultResidentError::InvalidPollInterval {
            setting: "vault poll interval".to_owned(),
            seconds: 0,
        })
    );
    assert!(!service.is_running());
}

#[test]
fn zero_estate_poll_interval_fails_start_and_remains_stopped() {
    let service = service_with(
        &MemoryVault::new(),
        VaultResidentConfig { poll_interval_seconds: 3600, estate_poll_seconds: 0 },
    );
    assert_eq!(
        service.start(),
        Err(VaultResidentError::InvalidPollInterval {
            setting: "estate poll interval".to_owned(),
            seconds: 0,
        })
    );
    assert!(!service.is_running());
}

/// The vault poll interval is checked before the estate poll interval, and
/// both before the vault directory.
#[test]
fn zero_intervals_and_missing_vault_report_the_vault_poll_interval() {
    let service = service_with(
        &MemoryVault::missing_root(),
        VaultResidentConfig { poll_interval_seconds: 0, estate_poll_seconds: 0 },
    );
    assert_eq!(
        service.start(),
        Err(VaultResidentError::InvalidPollInterval {
            setting: "vault poll interval".to_owned(),
            seconds: 0,
        })
    );
    assert!(!service.is_running());
}

#[test]
fn missing_vault_fails_start_and_remains_stopped() {
    let files = MemoryVault::missing_root();
    let path = files.vault_path().to_str().unwrap().to_owned();
    let service = service(&files);
    let error = service.start().unwrap_err();
    assert_eq!(error, VaultResidentError::VaultNotFound { path: path.clone() });
    assert_eq!(error.to_string(), format!("VaultResidentService: vault directory not found at '{path}'"));
    assert!(!service.is_running());
    service.stop();
}

#[test]
fn start_is_idempotent_and_runs_one_startup_cycle() {
    let service = service(&MemoryVault::new());
    let count = Arc::new(AtomicUsize::new(0));
    let calls = Arc::clone(&count);
    service.set_cycle_hook(Some(Arc::new(move |stage| {
        if matches!(stage, CycleStage::StartupResync) {
            calls.fetch_add(1, Ordering::SeqCst);
        }
    })));
    assert!(service.start().is_ok());
    assert!(service.is_running());
    assert!(service.start().is_ok());
    assert_eq!(count.load(Ordering::SeqCst), 1);
    service.stop();
}

/// A stopped service runs no cycle: a note deleted while it is stopped is
/// neither drained nor recorded as a blocked deletion.
#[test]
fn manual_cycles_are_zero_and_record_nothing_before_start_and_after_stop() {
    let files = MemoryVault::new();
    files.put("Notes/a.md", "A note");
    let service = service(&files);
    assert_eq!(service.check_vault_now(), ReconcileReport::default());
    assert_eq!(service.export_estate_now(), ReconcileReport::default());
    service.start().unwrap();
    service.stop();
    files.remove("Notes/a.md");
    assert_eq!(service.check_vault_now(), ReconcileReport::default());
    assert_eq!(service.export_estate_now(), ReconcileReport::default());
    assert!(service.blocked_deletions().is_empty());
}

#[test]
fn stop_releases_queued_cycle_without_waiting_for_admitted_cycle() {
    let service = service(&MemoryVault::new());
    service.start().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    service.set_cycle_hook(Some(Arc::new(move |stage| {
        if matches!(stage, CycleStage::VaultCheck) {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));
    let first_service = Arc::clone(&service);
    let first = thread::spawn(move || first_service.check_vault_now());
    entered_rx.recv().unwrap();
    let second_service = Arc::clone(&service);
    let second = thread::spawn(move || second_service.check_vault_now());
    while service.waiting_cycle_count() != 1 {
        thread::yield_now();
    }
    service.stop();
    assert_eq!(second.join().unwrap(), ReconcileReport::default());
    release_tx.send(()).unwrap();
    first.join().unwrap();
}

#[test]
fn stop_during_startup_prevents_resurrection_and_next_start_resyncs() {
    let service = service(&MemoryVault::new());
    let count = Arc::new(AtomicUsize::new(0));
    let calls = Arc::clone(&count);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    service.set_cycle_hook(Some(Arc::new(move |stage| {
        if matches!(stage, CycleStage::StartupResync)
            && calls.fetch_add(1, Ordering::SeqCst) == 0
        {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));
    let starting_service = Arc::clone(&service);
    let starting = thread::spawn(move || starting_service.start());
    entered_rx.recv().unwrap();
    service.stop();
    release_tx.send(()).unwrap();
    assert!(starting.join().unwrap().is_ok());
    assert!(!service.is_running());
    assert!(service.start().is_ok());
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert!(service.is_running());
    service.stop();
}
