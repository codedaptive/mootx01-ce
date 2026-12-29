// Shared setup of the estate catalog tests: scratch configuration
// directories, catalog readers and fixtures.
// Over 150 lines: the one shared setup file of the estate catalog tests (small-files rule 4).

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::estate_format::EstateFormatVersion;
use super::CatalogFile;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateManifest;
use super::EstateManifestEncryption;
use super::EstateRecord;
use super::file_identity::FileIdentity;
use super::normalize;

// Each test redirects the configuration directory for its own thread
// only, so the tests run in parallel without a lock.


pub(super) struct Scratch {
    pub(super) dir: PathBuf,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(super) fn scratch_dir() -> PathBuf {
    let dir = normalize(&std::env::temp_dir().join(format!("estate-catalog-{}", uuid::Uuid::new_v4())));
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(&dir).unwrap()
}

/// Point the catalog's configuration directory at a scratch directory for one test.
pub(super) fn configuration() -> Scratch {
    let dir = scratch_dir();
    EstateCatalog::set_configuration_directory_override(Some(dir.clone()));
    Scratch { dir }
}

pub(super) fn file() -> CatalogFile {
    serde_json::from_str(&fs::read_to_string(EstateCatalog::catalog_path()).unwrap()).unwrap()
}

/// The catalog file's identity: its inode. A save renames a new file over the
/// catalog, so the inode changes even when the bytes are the same.
#[cfg(unix)]
pub(super) fn catalog_file_id() -> u64 {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(EstateCatalog::catalog_path()).unwrap().ino()
}

/// The catalog file's modification time, standing in for its identity: std
/// exposes no stable file ID off unix. A save within the file system's
/// timestamp resolution of the previous one can go unseen.
#[cfg(not(unix))]
pub(super) fn catalog_file_id() -> std::time::SystemTime {
    fs::metadata(EstateCatalog::catalog_path()).unwrap().modified().unwrap()
}

pub(super) fn names(catalog: &EstateCatalog) -> Vec<&str> {
    catalog.records().iter().map(|r| r.name.as_str()).collect()
}

pub(super) fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub(super) fn sample_manifest_json(name: &str, extra: &str) -> String {
    format!(
        r#"{{"fileVersion":1,"name":"{name}","schemaVersion":1,"formatVersion":{{"major":1,"minor":8}},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"{extra}}}"#
    )
}

/// `<scratch>/volumes/big/research`, registered as `research`, with a
/// manifest declaring encryption and, when `database` is given, those bytes
/// as its `estate.sqlite`. No key exists anywhere: the selection must not
/// need one. Returns the registered record.
pub(super) fn registered_encrypted_estate(s: &Scratch, database: Option<&[u8]>) -> EstateRecord {
    let directory = s.dir.join("volumes/big/research");
    fs::create_dir_all(&directory).unwrap();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &directory, EstateBackend::Sqlite).unwrap();
    let record = catalog.record_named("research").unwrap().clone();
    let manifest = EstateManifest::new("research", 1, EstateFormatVersion::CURRENT,
                                       EstateManifestEncryption::Encrypted, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&manifest, &record).unwrap();
    if let Some(bytes) = database {
        fs::write(record.database_path(), bytes).unwrap();
    }
    record
}

/// `<scratch>/volumes/Big` exists and holds one file, `Marker` (the case
/// probe's sample name); `work` is registered at
/// `volumes/Big/Estates/Work`, which does not exist (an unmounted volume or
/// a deleted folder). Returns the existing parent.
pub(super) fn registered_absent_estate(s: &Scratch) -> PathBuf {
    let real = s.dir.join("volumes/Big");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("Marker"), b"").unwrap();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("work", &real.join("Estates/Work"), EstateBackend::Sqlite).unwrap();
    real
}

pub(super) fn identity_of<'a>(table: &'a [(&'a str, u64)]) -> impl Fn(&str) -> Option<FileIdentity> + 'a {
    move |name| table.iter().find(|(n, _)| *n == name).map(|(_, inode)| FileIdentity { device: 1, inode: (*inode).into() })
}

// MARK: Symbolic-linked estate directories

/// The fragment that every refusal of a symbolic-linked estate directory carries in its `detail`.
#[cfg(unix)]
pub(super) const SYMLINK_DIRECTORY_REFUSAL: &str = "is a symbolic link, not an estate directory";

/// True when the outcome is an `UnreadableEstateManifest` refusal whose detail contains `needle`.
#[cfg(unix)]
pub(super) fn refused_because(outcome: &Result<(), EstateCatalogError>, needle: &str) -> bool {
    matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { detail, .. }) if detail.contains(needle))
}

/// A real estate at `<scratch>/real/work` with a valid manifest and a regular
/// database, and `<scratch>/links/work` as a symbolic link to it. Returns the link.
#[cfg(unix)]
pub(super) fn symlinked_estate_fixture(s: &Scratch) -> PathBuf {
    let real = s.dir.join("real/work");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("estate.json"), sample_manifest_json("work", "")).unwrap();
    fs::write(real.join("estate.sqlite"), "x").unwrap();
    fs::create_dir_all(s.dir.join("links")).unwrap();
    let link = s.dir.join("links/work");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    link
}

// MARK: Mounted estates

/// Write a catalog file by hand: `default` and `research` registered, plus
/// the given `mounted` value spliced in verbatim (None leaves the key out).
pub(super) fn write_catalog(dir: &Path, mounted: Option<&str>) {
    let mounted_field = mounted.map(|m| format!(r#", "mounted": {m}"#)).unwrap_or_default();
    let base = path_string(dir);
    fs::write(EstateCatalog::catalog_path(), format!(
        r#"{{"version": 1, "defaultLocation": "{base}/databases", "estates": [
              {{"name": "default", "path": "{base}/databases/default"}},
              {{"name": "research", "path": "{base}/databases/research"}}
            ]{mounted_field}}}"#
    )).unwrap();
}
