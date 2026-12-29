//! Estate fixtures shared by the format-gate tests: the scratch setup, the estate
//! builders at a given stamp and posture, raw reads of the stamp, header, key and
//! manifest, and the estate-directory snapshots a refused open must leave byte for
//! byte unchanged.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{EstateManifestEncryption, EstateRecord};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::backup_for::backup_for;
use super::backup_for_path::backup_for_path;
use super::support_opens::close_mount;

/// The owner every SQLite open in this module names. The owner is an audit label
/// and does not change the format gate.
pub(super) const OWNER: &str = "test-owner";

/// The time written into the format row by a stamp. The stamp time is not under
/// test, so any fixed instant serves.
pub(super) const STAMP_MILLIS: i64 = 1_790_300_000_000;

/// The fixed past instant the maintenance open is given as `now_millis`, at or
/// after the fixture's stamp.
pub(super) const OPEN_MILLIS: i64 = 1_790_300_000_000;

/// The busy timeout the registry gives its SQLite connections, in seconds.
pub(super) const BUSY_TIMEOUT_SECS: f64 = 5.0;

/// The span encoder's provider id. `provision_default_encoder_if_absent` writes it
/// under the manifest's `embedding_provider` key for a new estate.
pub(super) const DEFAULT_ENCODER: &str = EstateCoordinator::ENCODER_PROVIDER_ID;

/// A format one minor version above the current format. A build that wrote this
/// stamp is newer than this runtime.
pub(super) const FUTURE: EstateFormatVersion = EstateFormatVersion {
    major: EstateFormatVersion::CURRENT.major,
    minor: EstateFormatVersion::CURRENT.minor + 1,
};

/// Points the configuration directory at the scratch root, and HOME and the XDG
/// directories at scratch space, as the sibling SQLite mount tests do, so an open
/// never reads or writes the operator's install.
pub(super) fn setup(scratch: &ScratchDir) {
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(
        scratch.path().to_path_buf(),
    ));
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));
}

/// The record of an estate named `name` under `estates/` in the scratch root.
pub(super) fn record_in(scratch: &ScratchDir, name: &str) -> EstateRecord {
    EstateRecord::new(name, scratch.join("estates").join(name))
}

/// The database path a SQLite open reports and refuses under.
pub(super) fn path_text(record: &EstateRecord) -> String {
    record.database_path().to_string_lossy().into_owned()
}

/// A raw storage handle on the estate file, opened the way the maintenance tests
/// open one.
pub(super) fn raw_storage(path: &str) -> Arc<dyn Storage> {
    Arc::new(
        SqliteStorage::new(
            EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite {
                    path: path.to_string(),
                    busy_timeout_secs: BUSY_TIMEOUT_SECS,
                },
            )
            .with_install_key_backup(backup_for_path(path)),
        )
        .expect("raw storage opens the estate file"),
    )
}

/// The stamp a raw read finds on the estate, or `None` when the estate is unstamped.
pub(super) fn stamp_of(path: &str) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(raw_storage(path))
        .read_if_present()
        .expect("the estate-format row reads")
}

/// Writes `version` as the estate's stamp through a raw handle, then releases it.
pub(super) fn restamp(path: &str, version: EstateFormatVersion) {
    let storage = raw_storage(path);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(version, STAMP_MILLIS)
        .expect("the estate-format stamp writes");
}

/// A complete estate at the current format, built by the maintenance open, which
/// creates the full schema. The coordinator's `close` stops and joins the content
/// queue's drain worker on this thread (`drop_ingest_queue`) and drops the
/// estate's Corpus and dreaming queue; dropping the registry then releases the
/// rest. CorpusKit's contract is that this teardown awaits the worker's exit
/// (CORPUSKIT_INTERFACE `dropIngestQueue`), and nothing allows the queue database to
/// close later, so `encrypted_estate_at` asserts that no `-wal` remains. A `-wal`
/// found there means some connection outlived this call: a defect to trace to its
/// holder, not a timing window the test allows.
pub(super) fn current_estate(path: &str) {
    let (registry, _report) =
        EstateRegistry::new_sqlite_for_maintenance_with(
            path,
            OWNER,
            EstateOpening { install_key_backup: Some(backup_for_path(path)), ..EstateOpening::MAINTENANCE },
            OPEN_MILLIS,
        )
        .expect("the maintenance open creates the estate at the current format");
    close_mount(&registry, &registry.default);
    drop(registry);
}

/// A complete estate whose stamp is `version`.
pub(super) fn estate_at(path: &str, version: EstateFormatVersion) {
    current_estate(path);
    if version != EstateFormatVersion::CURRENT {
        restamp(path, version);
    }
}

/// The first 16 bytes of every plaintext SQLite file. An encrypted estate file does
/// not begin with them.
pub(super) const SQLITE_PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// Requires an absent database path. Writes a sibling install key before creating
/// a complete encrypted estate through maintenance, then stamps `version` through
/// keyed storage. Before returning, all fixture connections are dropped and the
/// helper checks the key is present, the header is not plaintext SQLite, the
/// expected stamp reads through the adopted key, and no WAL remains.
pub(super) fn encrypted_estate_at(record: &EstateRecord, version: EstateFormatVersion) {
    let path = path_text(record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    persistence_kit::ensure_install_key(&record.directory, &backup_for(record)).expect("the install key is written beside the estate");
    estate_at(&path, version);
    assert!(
        record.directory.join(persistence_kit::INSTALL_KEY_FILE).is_file(),
        "precondition: db.key sits beside the estate"
    );
    assert_encrypted_file(&path);
    assert_eq!(stamp_of(&path), Some(version), "precondition: the encrypted fixture carries its stamp");
    assert_no_wal(&record.directory);
}

/// Rejects the plaintext SQLite header. Encrypted construction and a successful
/// keyed stamp read supply the other evidence that the file is encrypted.
pub(super) fn assert_encrypted_file(path: &str) {
    let bytes = std::fs::read(path).expect("the estate file reads");
    assert!(bytes.len() >= SQLITE_PLAINTEXT_MAGIC.len(), "the estate file must contain at least a 16-byte header");
    assert!(
        &bytes[..SQLITE_PLAINTEXT_MAGIC.len()] != SQLITE_PLAINTEXT_MAGIC,
        "the estate file must not have a plaintext SQLite header"
    );
}

/// Asserts no write-ahead log sits in the estate directory.
pub(super) fn assert_no_wal(dir: &Path) {
    let wal: Vec<String> = std::fs::read_dir(dir)
        .expect("the estate directory is readable")
        .map(|entry| entry.expect("a directory entry reads").file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with("-wal"))
        .collect();
    assert!(wal.is_empty(), "no -wal file may sit beside a cleanly closed estate: {wal:?}");
}

/// Creates the record's directory and a plaintext estate at `version` in it. Before
/// returning it checks that no `db.key` sits beside the estate, the plaintext header and
/// the stamp.
pub(super) fn plaintext_estate_at(record: &EstateRecord, version: EstateFormatVersion) {
    let path = path_text(record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    estate_at(&path, version);
    assert!(!key_beside(&record.directory), "precondition: no db.key sits beside the plaintext estate");
    assert_plaintext_file(&path);
    assert_eq!(stamp_of(&path), Some(version), "precondition: the plaintext fixture carries its stamp");
}

/// Requires the estate file at `path` to begin with the plaintext SQLite header. A
/// plaintext posture case relies on this: the posture gate reads such a file as plaintext.
pub(super) fn assert_plaintext_file(path: &str) {
    let bytes = std::fs::read(path).expect("the estate file reads");
    let magic: &[u8] = SQLITE_PLAINTEXT_MAGIC;
    assert!(bytes.starts_with(magic), "the estate file must begin with the plaintext SQLite header");
}

/// Whether anything sits at `db.key` beside the estate directory. Any entry counts, a
/// dangling link included, so only a missing entry reads as no key.
pub(super) fn key_beside(dir: &Path) -> bool {
    match std::fs::symlink_metadata(dir.join(persistence_kit::INSTALL_KEY_FILE)) {
        Ok(_) => true,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    }
}

/// The `encryption` the estate's `estate.json` records, read back through the catalog.
pub(super) fn manifest_encryption(record: &EstateRecord) -> EstateManifestEncryption {
    genius_locus_kit::EstateCatalog::read_manifest(record)
        .expect("the estate manifest reads")
        .encryption
}

/// The bytes of the estate's `estate.json`, compared before and after a refused open.
pub(super) fn manifest_bytes(record: &EstateRecord) -> Vec<u8> {
    std::fs::read(record.manifest_path()).expect("the estate manifest's bytes read")
}

/// The bytes of the estate's `db.key`, compared before and after an open or a refusal.
pub(super) fn key_bytes(record: &EstateRecord) -> Vec<u8> {
    std::fs::read(record.directory.join(persistence_kit::INSTALL_KEY_FILE)).expect("db.key reads")
}

pub(super) fn absent_estate_with_key(record: &EstateRecord) {
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    persistence_kit::ensure_install_key(&record.directory, &backup_for(record)).expect("the install key is written beside the estate");
    assert!(!record.database_path().exists(), "precondition: the estate file is absent");
    assert!(key_beside(&record.directory), "precondition: db.key sits beside the estate");
}

/// Writes `estate.json` for `record` at `encryption`, as an earlier open of that estate
/// would have left it. The helper writes only the manifest: an estate file beside it, if there
/// is one, is left as it is. The manifest's `created` instant is not under test.
pub(super) fn earlier_manifest_at(record: &EstateRecord, encryption: EstateManifestEncryption) {
    let manifest = genius_locus_kit::EstateManifest::new(
        record.name.clone(),
        genius_locus_kit_migrations::composite_schema_version(),
        EstateFormatVersion::CURRENT,
        encryption,
        genius_locus_kit_migrations::iso8601_utc(STAMP_MILLIS),
    );
    genius_locus_kit::EstateCatalog::write_manifest(&manifest, record).expect("the earlier estate.json is written");
}

// ---------------------------------------------------------------------------
// Estate-directory snapshots
// ---------------------------------------------------------------------------

/// Every file of an estate directory, by name and bytes, except SQLite's `-shm`
/// index and an empty `-wal`. The index is mapped on open, and an empty `-wal`
/// holds no frames (a read of a WAL file creates one, S-125 item 3), so neither
/// holds estate state and both are left out of the comparison. A non-empty
/// `-wal` is compared byte for byte.
pub(super) type Snapshot = BTreeMap<String, Vec<u8>>;

/// Every file in an estate directory, by name, except the `-shm` index and an
/// empty `-wal` (`Snapshot` says why).
pub(super) fn snapshot(dir: &Path) -> Snapshot {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("the estate directory is readable") {
        let entry = entry.expect("a directory entry reads");
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_file = entry.file_type().expect("the entry type reads").is_file();
        if name.ends_with("-shm") || !is_file {
            continue;
        }
        let bytes = std::fs::read(entry.path()).expect("the estate file reads");
        if name.ends_with("-wal") && bytes.is_empty() {
            continue;
        }
        files.insert(name, bytes);
    }
    files
}

/// Names each file that differs between two snapshots, with its size change and
/// its first differing byte. The text is for the failure message only.
pub(super) fn diff_snapshots(before: &Snapshot, after: &Snapshot) -> String {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let mut lines = Vec::new();
    for name in names {
        match (before.get(name), after.get(name)) {
            (Some(old), Some(new)) if old != new => {
                let first = old.iter().zip(new.iter()).position(|(a, b)| a != b);
                lines.push(format!(
                    "{name}: {} bytes became {} bytes, first differing byte {first:?}",
                    old.len(),
                    new.len()
                ));
            }
            (None, Some(new)) => lines.push(format!("{name}: created with {} bytes", new.len())),
            (Some(old), None) => lines.push(format!("{name}: removed (had {} bytes)", old.len())),
            _ => {}
        }
    }
    lines.join("; ")
}

/// Asserts that the estate directory holds the same files, with the same bytes,
/// as `before`.
pub(super) fn assert_untouched(dir: &Path, before: &Snapshot) {
    let after = snapshot(dir);
    assert!(
        after == *before,
        "a refused open must leave the estate directory unchanged: {}",
        diff_snapshots(before, &after)
    );
}
