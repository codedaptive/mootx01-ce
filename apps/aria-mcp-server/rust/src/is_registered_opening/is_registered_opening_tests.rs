// codechi:test rit
use super::is_registered_opening;
use genius_locus_kit::{EstateCatalog, EstateRecordKind};
use std::path::PathBuf;
use std::sync::Mutex;

static CATALOG_LOCK: Mutex<()> = Mutex::new(());

struct Scratch {
    dir: PathBuf,
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Create a scratch configuration directory, install it as the override,
/// and return a Scratch guard that restores the override on drop.
fn configuration() -> Scratch {
    let guard = CATALOG_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = std::env::temp_dir()
        .join(format!("aria-mcp-sel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    EstateCatalog::set_configuration_directory_override(Some(dir.clone()));
    Scratch { dir, _guard: guard }
}

/// `--in-memory` forces transient posture whatever the record kind says.
/// A mutation that drops `&& !in_memory` from `is_registered_opening` fails
/// this test.
#[test]
fn in_memory_always_transient_whatever_the_record_kind() {
    let s = configuration();
    let catalog = EstateCatalog::create().expect("create scratch catalog");
    let record = catalog.active();
    // Sanity: catalog creates a registered default record.
    assert_eq!(record.kind, EstateRecordKind::Registered);
    // The claim: in-memory overrides the registered kind → transient posture.
    assert!(!is_registered_opening(&record.kind, true));
    drop(s);
}

/// A registered record without `--in-memory` → registered posture.
#[test]
fn registered_record_without_in_memory_is_registered() {
    let s = configuration();
    let catalog = EstateCatalog::create().expect("create scratch catalog");
    let record = catalog.active();
    assert_eq!(record.kind, EstateRecordKind::Registered);
    assert!(is_registered_opening(&record.kind, false));
    drop(s);
}

/// A transient record (path-selected) is never registered regardless of
/// `--in-memory`.
#[test]
fn transient_record_is_always_transient() {
    let s = configuration();
    // Create the catalog so open_selecting can find it.
    EstateCatalog::create().expect("create scratch catalog");
    // Attach a transient estate by path (<dir>/<name> selector).
    let transient_path = s.dir.join("scratch/bench");
    std::fs::create_dir_all(&transient_path).unwrap();
    let selector = format!("{}/bench", s.dir.join("scratch").to_string_lossy());
    let catalog = EstateCatalog::open_selecting(&selector).expect("open transient by path");
    let record = catalog.active();
    assert_eq!(record.kind, EstateRecordKind::Transient);
    assert!(!is_registered_opening(&record.kind, false));
    assert!(!is_registered_opening(&record.kind, true));
    drop(s);
}
