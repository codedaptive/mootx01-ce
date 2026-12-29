// codechi:test rit
use std::path::Path;

use crate::error::VaultKitError;
use crate::note_ir::{Block, NoteIR};
use crate::resident::resident_import_snapshot_adapter::ResidentImportSnapshotAdapter;
use crate::vault_adapter::VaultAdapter;

fn note(key: &str, body: &str) -> NoteIR {
    NoteIR::with_moot_id(key, vec![Block::markdown(body)], Default::default(), vec![], vec![], "", None, None, None)
}

#[test]
fn reads_serve_the_screened_notes_without_touching_the_vault() {
    let adapter = ResidentImportSnapshotAdapter { notes: vec![note("a/one", "One"), note("two", "Two")] };
    let read = adapter.to_ir(Path::new("/no/such/vault")).unwrap();
    assert_eq!(read.iter().map(|note| note.stable_source_key.as_str()).collect::<Vec<_>>(), vec!["a/one", "two"]);
    assert_eq!(read.iter().map(NoteIR::flattened_body).collect::<Vec<_>>(), vec!["One", "Two"]);
}

#[test]
fn filtered_reads_keep_only_the_listed_paths() {
    let adapter = ResidentImportSnapshotAdapter { notes: vec![note("a/one", "One"), note("two", "Two")] };
    let paths = ["two.md".to_owned()].into_iter().collect();
    let read = adapter.to_ir_filtered(Path::new("/no/such/vault"), Some(&paths)).unwrap();
    assert_eq!(read.iter().map(|note| note.stable_source_key.as_str()).collect::<Vec<_>>(), vec!["two"]);
}

#[test]
fn writes_are_refused() {
    let adapter = ResidentImportSnapshotAdapter { notes: vec![] };
    let error = adapter.from_ir(&[note("a", "A")], Path::new("/no/such/vault")).unwrap_err();
    assert!(
        matches!(&error, VaultKitError::AdapterError(message) if message == "Resident import snapshots do not support vault writes"),
        "{error:?}"
    );
}
