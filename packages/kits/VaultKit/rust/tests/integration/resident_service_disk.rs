use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use vault_kit::{BlockedVaultDeletion, ResidentClock, VaultResidentConfig, VaultResidentError, VaultResidentService};

use crate::common::TempPath;

const NOW: i64 = 1_700_000_000_000;

fn service(path: &Path) -> VaultResidentService {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(store, OwnerCredentials::new("resident-disk-test"), 0, 100).unwrap();
    let clock: ResidentClock = Arc::new(|| NOW);
    VaultResidentService::new(
        Arc::new(Mutex::new(coordinator)), handle, path,
        VaultResidentConfig { poll_interval_seconds: 1, estate_poll_seconds: 3600 }, clock,
    )
}

fn write(root: &Path, relative: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "text").unwrap();
}

#[test]
fn missing_directory_returns_vault_not_found_with_exact_message() {
    let vault = TempPath::dir("resident-service");
    let path = vault.path().join("missing");
    let error = service(&path).start().unwrap_err();
    assert_eq!(error, VaultResidentError::VaultNotFound { path: path.display().to_string() });
    assert_eq!(error.to_string(), format!("VaultResidentService: vault directory not found at '{}'", path.display()));
}

#[test]
fn file_path_returns_vault_not_found() {
    let vault = TempPath::dir("resident-service");
    let path = vault.path().join("file.md");
    fs::write(&path, "text").unwrap();
    let error = service(&path).start().unwrap_err();
    assert_eq!(error, VaultResidentError::VaultNotFound { path: path.display().to_string() });
    assert_eq!(error.to_string(), format!("VaultResidentService: vault directory not found at '{}'", path.display()));
}

#[test]
fn timed_tick_records_deleted_file_with_clock_instant() {
    let vault = TempPath::dir("resident-service");
    write(vault.path(), "Notes/a.md");
    let service = service(vault.path());
    service.start().unwrap();
    fs::remove_file(vault.path().join("Notes/a.md")).unwrap();
    let expected = vec![BlockedVaultDeletion::new("Notes/a.md".into(), NOW)];
    let deadline = Instant::now() + Duration::from_secs(15);
    while service.blocked_deletions() != expected && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(service.blocked_deletions(), expected);
    service.stop();
}

#[test]
fn stopped_service_does_not_record_a_later_deletion() {
    let vault = TempPath::dir("resident-service");
    write(vault.path(), "Notes/after.md");
    let service = service(vault.path());
    service.start().unwrap();
    service.stop();
    fs::remove_file(vault.path().join("Notes/after.md")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        assert!(service.blocked_deletions().is_empty());
        thread::sleep(Duration::from_millis(100));
    }
    assert!(service.blocked_deletions().is_empty());
}
