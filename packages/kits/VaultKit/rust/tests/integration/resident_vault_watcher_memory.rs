use std::sync::{Arc, Mutex};

use vault_kit::test_seams::{check_watcher_now, poll_watcher, watcher_over, MemoryVault, SnapshotDelta};
use vault_kit::VaultWatcher;

type Deliveries = Arc<Mutex<Vec<(Vec<String>, Vec<String>)>>>;

fn start(watcher: &VaultWatcher, deliveries: &Deliveries) {
    let deliveries = Arc::clone(deliveries);
    watcher
        .start(move |changed, deleted| deliveries.lock().unwrap().push((changed, deleted)))
        .unwrap();
}

#[test]
fn start_seeds_existing_files_without_delivery() {
    let vault = MemoryVault::new();
    vault.put("existing.md", "before");
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    check_watcher_now(&watcher);
    watcher.stop();
    assert!(deliveries.lock().unwrap().is_empty());
}

#[test]
fn put_after_start_is_delivered_as_changed_sorted() {
    let vault = MemoryVault::new();
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    vault.put("z.md", "Z");
    vault.put("a.md", "A");
    check_watcher_now(&watcher);
    watcher.stop();
    assert_eq!(*deliveries.lock().unwrap(), vec![(vec!["a.md".to_owned(), "z.md".to_owned()], vec![])]);
}

#[test]
fn removal_is_delivered_as_deleted_sorted() {
    let vault = MemoryVault::new();
    vault.put("z.md", "Z");
    vault.put("a.md", "A");
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    vault.remove("z.md");
    vault.remove("a.md");
    check_watcher_now(&watcher);
    watcher.stop();
    assert_eq!(*deliveries.lock().unwrap(), vec![(vec![], vec!["a.md".to_owned(), "z.md".to_owned()])]);
}

#[test]
fn unchanged_snapshot_is_not_delivered() {
    let vault = MemoryVault::new();
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    vault.put("note.md", "first");
    check_watcher_now(&watcher);
    check_watcher_now(&watcher);
    watcher.stop();
    assert_eq!(*deliveries.lock().unwrap(), vec![(vec!["note.md".to_owned()], vec![])]);
}

#[test]
fn stopped_watcher_does_not_poll_or_deliver() {
    let vault = MemoryVault::new();
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    watcher.stop();
    vault.put("note.md", "after stop");
    check_watcher_now(&watcher);
    assert_eq!(poll_watcher(&watcher), None);
    assert!(deliveries.lock().unwrap().is_empty());
}

#[test]
fn second_start_preserves_handler_and_snapshot() {
    let vault = MemoryVault::new();
    let watcher = watcher_over(&vault, 3600);
    let first = Deliveries::default();
    let second = Deliveries::default();
    start(&watcher, &first);
    vault.put("note.md", "between starts");
    start(&watcher, &second);
    check_watcher_now(&watcher);
    watcher.stop();
    assert_eq!(*first.lock().unwrap(), vec![(vec!["note.md".to_owned()], vec![])]);
    assert!(second.lock().unwrap().is_empty());
}

#[test]
fn poll_returns_delta_synchronously_and_advances_snapshot() {
    let vault = MemoryVault::new();
    vault.put("old.md", "old");
    let watcher = watcher_over(&vault, 3600);
    let deliveries = Deliveries::default();
    start(&watcher, &deliveries);
    vault.remove("old.md");
    vault.put("new.md", "new");
    let delta = poll_watcher(&watcher);
    let next = poll_watcher(&watcher);
    watcher.stop();
    assert_eq!(delta, Some(SnapshotDelta { changed: vec!["new.md".to_owned()], deleted: vec!["old.md".to_owned()] }));
    assert_eq!(next, Some(SnapshotDelta { changed: vec![], deleted: vec![] }));
    assert!(deliveries.lock().unwrap().is_empty());
}
