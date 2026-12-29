// Shared setup of the remove_manifest tests: records, listings and file captures.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::estate_format::EstateFormatVersion;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateManifest;
use super::EstateManifestEncryption;
use super::EstateRecord;
use super::test_support::*;

// MARK: Removing an estate's manifest

/// A valid plaintext manifest for an estate named `name`.
pub(super) fn manifest_for(name: &str) -> EstateManifest {
    EstateManifest::new(name, 1, EstateFormatVersion::CURRENT, EstateManifestEncryption::Plaintext,
                        "2026-09-08T00:00:00Z")
}

/// A catalog with `name` registered at `directory` on `backend`. Only the
/// catalog file is written; the estate directory is the caller's to make.
pub(super) fn catalog_registering(name: &str, directory: &Path, backend: EstateBackend) -> EstateCatalog {
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register(name, directory, backend).unwrap();
    catalog
}

/// The registered record of `name` in `catalog`.
pub(super) fn registered(catalog: &EstateCatalog, name: &str) -> EstateRecord {
    catalog.record_named(name).unwrap().clone()
}

/// The names in `directory`, sorted.
pub(super) fn listing(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(directory).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// True when `path` is a symbolic link, whether or not its target exists.
pub(super) fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

// MARK: Removing an estate's manifest against the inspected record

/// A valid plaintext manifest for `name` with the supplied `created` stamp;
/// distinct stamps distinguish manifests of the same name byte for byte.
pub(super) fn dated_manifest(name: &str, created: &str) -> EstateManifest {
    EstateManifest::new(name, 1, EstateFormatVersion::CURRENT, EstateManifestEncryption::Plaintext, created)
}

/// The bytes at `path`, or None when nothing readable is there, so a removed
/// file reads as a change rather than a panic.
pub(super) fn bytes_at(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok()
}

/// The bytes each of `paths` holds now.
pub(super) fn capture(paths: &[PathBuf]) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    paths.iter().map(|path| (path.clone(), bytes_at(path))).collect()
}

/// Fails at the first path whose optional readable bytes differ from capture;
/// absent and unreadable files both yield None. A bare condition names the
/// path rather than printing two byte arrays.
pub(super) fn assert_captured_unchanged(before: &[(PathBuf, Option<Vec<u8>>)]) {
    for (path, bytes) in before {
        assert!(&bytes_at(path) == bytes, "{} changed or was removed", path.display());
    }
}

/// An unrelated file beside the catalog file. A refused call leaves it alone.
pub(super) fn write_sentinel(s: &Scratch) -> PathBuf {
    let path = s.dir.join("unrelated.txt");
    fs::write(&path, "sentinel").unwrap();
    path
}
