// codechi:test rit
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use std::time::SystemTime;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::resident::memory_resident_vault_files::MemoryResidentVaultFiles;
use crate::resident::resident_manifest_stamps::ResidentManifestStamps;
use crate::resident::resident_vault_files::ResidentVaultFiles;
use crate::vault_adapter::VaultProgress;
use crate::{VaultExportManifest, VaultExportManifestEntry};

/// SHA-256 of "abc" (FIPS 180-2 example).
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
/// SHA-256 of the empty string (FIPS 180-4 test vector).
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const NOW: i64 = 1_700_000_000_000;
const STAMPED: &[u8] = br#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"row"}}}"#;

fn manifest(files: &MemoryResidentVaultFiles) -> VaultExportManifest {
    files.read_manifest().unwrap().unwrap()
}

fn texts(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(path, text)| ((*path).to_owned(), (*text).to_owned())).collect()
}

#[test]
fn preclear_keeps_a_current_hash_and_clears_every_row_id() {
    let files = MemoryResidentVaultFiles::new();
    files.set_manifest_bytes(Some(STAMPED));
    ResidentManifestStamps::preclear(&texts(&[("a.md", "x"), ("b.md", "abc")]), &files, NOW);
    let output = manifest(&files);
    assert_eq!(output.files.len(), 2);
    assert_eq!(output.files["a.md"], VaultExportManifestEntry::new("old".into(), None));
    assert_eq!(output.files["b.md"], VaultExportManifestEntry::new(ABC.into(), None));
}

#[test]
fn preclear_of_no_paths_writes_nothing() {
    let files = MemoryResidentVaultFiles::new();
    ResidentManifestStamps::preclear(&BTreeMap::new(), &files, NOW);
    assert_eq!(files.manifest_bytes(), None);
}

#[test]
fn commit_of_no_stamps_writes_nothing() {
    let files = MemoryResidentVaultFiles::new();
    ResidentManifestStamps::default().commit(&files, NOW);
    assert_eq!(files.manifest_bytes(), None);
}

#[test]
fn commit_writes_the_floor_of_the_clock_in_whole_seconds() {
    let files = MemoryResidentVaultFiles::new();
    let mut stamps = ResidentManifestStamps::default();
    stamps.stamp("a.md", "abc", Some("row".into()));
    stamps.commit(&files, NOW + 999);
    let output = manifest(&files);
    assert_eq!(output.exported_at, "2023-11-14T22:13:20Z");
    assert_eq!(output.version, Some(2));
    assert_eq!(output.files["a.md"], VaultExportManifestEntry::new(ABC.into(), Some("row".into())));
}

#[test]
fn a_later_stamp_of_a_path_replaces_the_earlier() {
    let files = MemoryResidentVaultFiles::new();
    let mut stamps = ResidentManifestStamps::default();
    stamps.stamp("a.md", "first", Some("one".into()));
    stamps.stamp("a.md", "abc", Some("two".into()));
    stamps.commit(&files, NOW);
    let output = manifest(&files);
    assert_eq!(output.note_count, 1);
    assert_eq!(output.files["a.md"], VaultExportManifestEntry::new(ABC.into(), Some("two".into())));
}

#[test]
fn canonical_batch_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json"
    ))).unwrap();
    for case in fixture["canonicalKeyBatch"].as_array().unwrap() {
        let files = MemoryResidentVaultFiles::new();
        let mut stamps = ResidentManifestStamps::default();
        for stamp in case["stamps"].as_array().unwrap() {
            stamps.stamp(stamp["path"].as_str().unwrap(), stamp["text"].as_str().unwrap(), stamp["drawerID"].as_str().map(str::to_owned));
        }
        stamps.commit(&files, case["stampedAtEpochSeconds"].as_i64().unwrap() * 1000);
        let actual = files.manifest_bytes().unwrap();
        assert_eq!(String::from_utf8(actual).unwrap(), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn commit_keeps_other_paths_stamps() {
    let files = MemoryResidentVaultFiles::new();
    files.set_manifest_bytes(Some(STAMPED));
    let mut stamps = ResidentManifestStamps::default();
    stamps.stamp("b.md", "abc", None);
    stamps.commit(&files, NOW);
    let output = manifest(&files);
    assert_eq!(output.files["a.md"], VaultExportManifestEntry::new("old".into(), Some("row".into())));
    assert_eq!(output.files["b.md"], VaultExportManifestEntry::new(ABC.into(), None));
}

#[test]
fn restart_reads_the_manifest() {
    let files = MemoryResidentVaultFiles::new();
    files.set_manifest_bytes(Some(STAMPED));
    let read = ResidentManifestStamps::read_for_restart(&files).unwrap();
    assert_eq!(read.version, Some(2));
    assert_eq!(read.files["a.md"].drawer_id.as_deref(), Some("row"));
}

#[test]
fn an_unreadable_manifest_is_stampless_and_left_unchanged() {
    let files = MemoryResidentVaultFiles::new();
    files.set_manifest_bytes(Some(b"not json"));
    assert_eq!(ResidentManifestStamps::read_for_restart(&files), None);
    let mut stamps = ResidentManifestStamps::default();
    stamps.stamp("a.md", "abc", Some("row".into()));
    stamps.commit(&files, NOW);
    ResidentManifestStamps::preclear(&texts(&[("a.md", "abc")]), &files, NOW);
    assert_eq!(files.manifest_bytes(), Some(b"not json".to_vec()));
}

#[test]
fn a_newer_manifest_is_left_unchanged_by_a_commit() {
    let files = MemoryResidentVaultFiles::new();
    let newer = br#"{"version":3,"exportedAt":"old","noteCount":0,"files":{}}"#;
    files.set_manifest_bytes(Some(newer));
    let mut stamps = ResidentManifestStamps::default();
    stamps.stamp("a.md", "abc", Some("row".into()));
    stamps.commit(&files, NOW);
    assert_eq!(files.manifest_bytes(), Some(newer.to_vec()));
}

struct ReadableManifest {
    current: VaultExportManifest,
    merges: Mutex<Vec<BTreeMap<String, VaultExportManifestEntry>>>,
}

impl ResidentVaultFiles for ReadableManifest {
    fn vault_path(&self) -> &Path { Path::new("/manifest") }
    fn is_directory(&self) -> bool { true }
    fn markdown_modification_times(&self) -> HashMap<String, Option<SystemTime>> { HashMap::new() }
    fn notes(&self, _: Option<&HashSet<String>>) -> Result<Vec<NoteIR>, VaultKitError> { Ok(vec![]) }
    fn text(&self, _: &str) -> Result<String, VaultKitError> { Ok(String::new()) }
    fn write(&self, _: &[NoteIR], _: Option<&VaultProgress<'_>>, _: &HashSet<String>) -> Result<(), VaultKitError> { Ok(()) }
    fn read_manifest(&self) -> Result<Option<VaultExportManifest>, VaultKitError> { Ok(Some(self.current.clone())) }
    fn merge_manifest(&self, stamps: &BTreeMap<String, VaultExportManifestEntry>, _: i64) -> Result<(), VaultKitError> {
        self.merges.lock().unwrap().push(stamps.clone());
        Ok(())
    }
}

#[test]
fn canonical_key_preclear_keeps_equivalent_manifest_hash() {
    let files = ReadableManifest {
        current: VaultExportManifest::decode("{\"version\":2,\"exportedAt\":\"old\",\"files\":{\"cafe\u{301}.md\":{\"sha256\":\"old\",\"drawerID\":\"row\"}}}".as_bytes()).unwrap(),
        merges: Mutex::new(vec![]),
    };
    ResidentManifestStamps::preclear(&texts(&[("café.md", "abc")]), &files, NOW);
    assert_eq!(*files.merges.lock().unwrap(), vec![BTreeMap::from([("café.md".to_owned(), VaultExportManifestEntry::new("old".into(), None))])]);
}

#[test]
fn canonical_key_preclear_non_equivalent_key_is_not_found() {
    let files = ReadableManifest {
        current: VaultExportManifest::decode(br#"{"version":2,"exportedAt":"old","files":{"cafe.md":{"sha256":"old","drawerID":"row"}}}"#).unwrap(),
        merges: Mutex::new(vec![]),
    };
    ResidentManifestStamps::preclear(&texts(&[("café.md", "abc")]), &files, NOW);
    assert_eq!(*files.merges.lock().unwrap(), vec![BTreeMap::from([("café.md".to_owned(), VaultExportManifestEntry::new(ABC.into(), None))])]);
}

/// Vault files whose manifest read always fails and whose merges are kept.
#[derive(Default)]
struct UnreadableManifest {
    merges: Mutex<Vec<(BTreeMap<String, VaultExportManifestEntry>, i64)>>,
}

impl ResidentVaultFiles for UnreadableManifest {
    fn vault_path(&self) -> &Path { Path::new("/unreadable-manifest") }
    fn is_directory(&self) -> bool { true }
    fn markdown_modification_times(&self) -> HashMap<String, Option<SystemTime>> { HashMap::new() }
    fn notes(&self, _: Option<&HashSet<String>>) -> Result<Vec<NoteIR>, VaultKitError> { Ok(vec![]) }
    fn text(&self, _: &str) -> Result<String, VaultKitError> { Ok(String::new()) }
    fn write(&self, _: &[NoteIR], _: Option<&VaultProgress<'_>>, _: &HashSet<String>) -> Result<(), VaultKitError> { Ok(()) }
    fn read_manifest(&self) -> Result<Option<VaultExportManifest>, VaultKitError> {
        Err(VaultKitError::AdapterError("The export manifest is not valid JSON".into()))
    }
    fn merge_manifest(&self, stamps: &BTreeMap<String, VaultExportManifestEntry>, stamped_at_epoch_seconds: i64) -> Result<(), VaultKitError> {
        self.merges.lock().unwrap().push((stamps.clone(), stamped_at_epoch_seconds));
        Ok(())
    }
}

#[test]
fn preclear_over_an_unreadable_manifest_merges_the_text_hashes() {
    let files = UnreadableManifest::default();
    ResidentManifestStamps::preclear(&texts(&[("a.md", "abc"), ("b.md", "")]), &files, NOW);
    let expected = BTreeMap::from([
        ("a.md".to_owned(), VaultExportManifestEntry::new(ABC.into(), None)),
        ("b.md".to_owned(), VaultExportManifestEntry::new(EMPTY.into(), None)),
    ]);
    assert_eq!(*files.merges.lock().unwrap(), vec![(expected, 1_700_000_000)]);
}

#[test]
fn preclear_over_an_unreadable_manifest_logs_one_line_naming_the_read_error() {
    let mut lines = Vec::new();
    ResidentManifestStamps::preclear_logging(&texts(&[("a.md", "abc")]), &UnreadableManifest::default(), NOW, &mut |line| lines.push(line.to_owned()));
    assert_eq!(
        lines,
        vec!["[vault-resident] export manifest unreadable; pre-clear keeps the text hashes: VaultKit adapter error: The export manifest is not valid JSON".to_owned()]
    );
}

#[test]
fn preclear_over_a_readable_manifest_logs_nothing() {
    let files = MemoryResidentVaultFiles::new();
    files.set_manifest_bytes(Some(STAMPED));
    let mut lines = Vec::new();
    ResidentManifestStamps::preclear_logging(&texts(&[("a.md", "abc")]), &files, NOW, &mut |line| lines.push(line.to_owned()));
    assert_eq!(lines, Vec::<String>::new());
}
