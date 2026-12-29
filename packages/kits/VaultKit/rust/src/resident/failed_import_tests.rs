// codechi:test zut
use crate::resident::failed_import::FailedImport;
use std::collections::HashSet;

fn paths(items: &[&str]) -> HashSet<String> { items.iter().map(|s| (*s).into()).collect() }
fn failure(paths: Option<HashSet<String>>) -> FailedImport {
    FailedImport { paths, generation: 4, classify_startup_notes: true }
}

#[test]
fn no_failure_leaves_requested_paths_unchanged() {
    assert_eq!(FailedImport::import_paths(None, Some(paths(&["a.md"]))), Some(paths(&["a.md"])));
    assert_eq!(FailedImport::import_paths(None, None), None);
}

#[test]
fn requested_whole_vault_wins() {
    assert_eq!(FailedImport::import_paths(Some(&failure(Some(paths(&["a.md"])))), None), None);
}

#[test]
fn previous_whole_vault_failure_wins() {
    assert_eq!(FailedImport::import_paths(Some(&failure(None)), Some(paths(&["a.md"]))), None);
}

#[test]
fn scoped_paths_are_unioned() {
    assert_eq!(FailedImport::import_paths(Some(&failure(Some(paths(&["a.md", "b.md"])))), Some(paths(&["b.md", "c.md"]))), Some(paths(&["a.md", "b.md", "c.md"])));
}
