// codechi:test rit
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use uuid::Uuid;

use crate::error::VaultKitError;
use crate::note_ir::{Block, NoteIR};
use crate::resident::memory_resident_vault_files::MemoryResidentVaultFiles;
use crate::resident::resident_export_record::ResidentExportRecord;
use crate::resident::resident_export_recorder_adapter::ResidentExportRecorderAdapter;
use crate::resident::resident_exported_note::ResidentExportedNote;
use crate::resident::resident_vault_files::ResidentVaultFiles;
use crate::vault_adapter::VaultAdapter;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

const ONE: Uuid = Uuid::from_u128(1);
const TWO: Uuid = Uuid::from_u128(2);

fn note(key: &str, body: &str, lineage: Option<Uuid>) -> NoteIR {
    NoteIR::with_moot_id(key, vec![Block::markdown(body)], Default::default(), vec![], vec![], "", None, None, lineage)
}

fn notes() -> Vec<NoteIR> {
    vec![note("w/r/one", "Body one", Some(ONE)), note("w/r/two", "Body two", Some(TWO)), note("w/r/three", "Body three", None)]
}

fn recorder() -> (ResidentExportRecorderAdapter, Arc<ResidentExportRecord>, Arc<MemoryResidentVaultFiles>) {
    let record = Arc::new(ResidentExportRecord::default());
    let files = Arc::new(MemoryResidentVaultFiles::new());
    (ResidentExportRecorderAdapter { record: Arc::clone(&record), files: files.clone() }, record, files)
}

#[test]
fn records_each_written_note_with_a_lineage_and_the_text_written() {
    let (adapter, record, files) = recorder();
    let held: HashSet<String> = ["w/r/two.md".to_owned()].into_iter().collect();
    adapter.from_ir_withholding(&notes(), Path::new("/vault"), None, &held).unwrap();
    let (recorded, written) = record.snapshot();
    assert!(written);
    let text = files.read("w/r/one.md").unwrap();
    assert!(text.contains("Body one"), "{text}");
    assert_eq!(recorded, vec![ResidentExportedNote {
        lineage_id: ONE,
        vault_path: "w/r/one.md".into(),
        text,
        estate_content: "Body one".into(),
    }]);
    assert_eq!(files.read("w/r/two.md"), None);
    assert!(files.read("w/r/three.md").is_some_and(|text| text.contains("Body three")));
    assert!(files.read("w/r/index.md").is_some_and(|index| index.contains("[two](two.md)")));
}

#[test]
fn plain_writes_withhold_nothing() {
    let (adapter, record, files) = recorder();
    adapter.from_ir(&notes(), Path::new("/vault")).unwrap();
    let (recorded, written) = record.snapshot();
    assert!(written);
    assert_eq!(recorded.iter().map(|note| note.vault_path.as_str()).collect::<Vec<_>>(), vec!["w/r/one.md", "w/r/two.md"]);
    assert!(files.read("w/r/two.md").is_some_and(|text| text.contains("Body two")));
}

#[test]
fn a_write_failing_partway_leaves_the_record_unwritten() {
    let (adapter, record, files) = recorder();
    files.set_write_fails("w/r/two.md", true);
    assert!(adapter.from_ir_withholding(&notes(), Path::new("/vault"), None, &HashSet::new()).is_err());
    let (recorded, written) = record.snapshot();
    assert!(!written);
    assert_eq!(
        recorded.iter().map(|note| (note.lineage_id, note.vault_path.as_str(), note.text.as_str())).collect::<Vec<_>>(),
        vec![(ONE, "w/r/one.md", "---\ntype: Note\n---\nBody one"), (TWO, "w/r/two.md", "---\ntype: Note\n---\nBody two")]
    );
    assert!(files.read("w/r/one.md").is_some());
    assert_eq!(files.read("w/r/two.md"), None);
}

#[test]
fn a_failing_folder_index_write_leaves_the_record_unwritten() {
    let (adapter, record, files) = recorder();
    files.set_write_fails("w/r/index.md", true);
    assert!(adapter.from_ir(&notes(), Path::new("/vault")).is_err());
    assert!(!record.snapshot().1);
    assert!(files.read("w/r/three.md").is_some());
}

#[test]
fn recorded_paths_are_precleared_before_the_write() {
    let record = Arc::new(ResidentExportRecord::at(1_700_000_000_000));
    let files = Arc::new(MemoryResidentVaultFiles::new());
    files.set_manifest_bytes(Some(br#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"w/r/one.md":{"sha256":"old","drawerID":"row"}}}"#));
    files.set_write_fails("w/r/one.md", true);
    let adapter = ResidentExportRecorderAdapter { record: Arc::clone(&record), files: files.clone() };
    let held: HashSet<String> = ["w/r/two.md".to_owned()].into_iter().collect();
    assert!(adapter.from_ir_withholding(&notes(), Path::new("/vault"), None, &held).is_err());
    let manifest = files.read_manifest().unwrap().unwrap();
    assert_eq!(manifest.exported_at, "2023-11-14T22:13:20Z");
    assert_eq!(manifest.files.keys().collect::<Vec<_>>(), vec!["w/r/one.md"]);
    assert_eq!(manifest.files["w/r/one.md"], crate::VaultExportManifestEntry::new("old".into(), None));
}

#[test]
fn canonical_batch_recorder_preclears_one_entry_per_path() {
    let record = Arc::new(ResidentExportRecord::at(1_700_000_000_000));
    let files = Arc::new(MemoryResidentVaultFiles::new());
    files.set_write_fails("w/r/caf\u{e9}.md", true);
    let adapter = ResidentExportRecorderAdapter { record, files: files.clone() };
    let notes = [note("w/r/caf\u{e9}", "Body two", Some(TWO)), note("w/r/cafe\u{301}", "Body one", Some(ONE))];
    assert!(adapter.from_ir_withholding(&notes, Path::new("/vault"), None, &HashSet::new()).is_err());
    let manifest: serde_json::Value = serde_json::from_slice(&files.manifest_bytes().unwrap()).unwrap();
    assert_eq!(manifest["files"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), vec!["w/r/caf\u{e9}.md"]);
    assert_eq!(manifest["files"]["w/r/caf\u{e9}.md"]["sha256"], "44b5563e0c62d2e9dbc501784b4571830194ec2e3dc551b552701a8281a8eb00");
}

#[test]
fn reads_are_refused() {
    let (adapter, _, _) = recorder();
    let error = adapter.to_ir(Path::new("/vault")).unwrap_err();
    assert!(
        matches!(&error, VaultKitError::AdapterError(message) if message == "Resident export recorders do not support vault reads"),
        "{error:?}"
    );
}
