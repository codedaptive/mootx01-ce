use aria_mcp::estate_registry::EstateRegistry;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

/// The LocusKit clock for the unstamped fixture. It is the registry's own
/// in-memory anchor, so the fixture is the estate a serve open would create. The
/// value is a fixed instant, which keeps the fixture deterministic.
const INIT_NOW: i64 = 1_700_000_000_000;

/// A non-empty estate with a schema ledger and no format stamp. LocusKit's open
/// creates its tables, the PersistenceKit ledger and its manifest, and no GLK open runs the migration chain that would stamp it.
fn unstamped_estate(path: &str) {
    let store = SqliteDrawerStore::from_path(path, INIT_NOW, None, BUSY_TIMEOUT_SECS)
        .expect("LocusKit creates the unstamped estate");
    drop(store);
}

/// A non-empty estate with no format stamp is refused by a mount, and the file is
/// left as it was.
#[test]
fn mount_refuses_an_unstamped_estate_and_leaves_the_file_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-unstamped");
    setup(&scratch);
    let record = record_in(&scratch, "unstamped");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    unstamped_estate(&path);
    assert_eq!(stamp_of(&path), None, "precondition: the fixture carries no format stamp");
    let before = snapshot(&record.directory);

    let registry = EstateRegistry::new_inmemory_bare();
    let error = expect_mount_refusal(&registry, &record);
    assert_eq!(error, format!("aria-mcp: cannot open SQLite estate at {path:?}: estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"));
    assert_untouched(&record.directory, &before);
}

/// The serve open refuses an unstamped estate and leaves the file as it was.
#[test]
fn serve_open_refuses_an_unstamped_estate_and_leaves_the_file_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-unstamped");
    setup(&scratch);
    let record = record_in(&scratch, "unstamped");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    unstamped_estate(&path);
    assert_eq!(stamp_of(&path), None, "precondition: the fixture carries no format stamp");
    let before = snapshot(&record.directory);

    let error = expect_serve_refusal(&path);
    assert_eq!(error, format!("aria-mcp: cannot open SQLite estate at {path:?}: estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"));
    assert_untouched(&record.directory, &before);
}
