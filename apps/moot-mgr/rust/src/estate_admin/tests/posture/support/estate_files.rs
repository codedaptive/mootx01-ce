// The estate files a posture test makes and inspects: one SQLite storage's file, its bytes,
// and the estates directory's key.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use persistence_kit::install_key_path;
use persistence_kit::storage::Storage;

use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::tests::support::TEST_NOW_SECS;
use crate::estate_admin::EstateAdmin;

/// The first 16 bytes of every plaintext SQLite file. An encrypted file starts with other bytes.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// Construct SQLite storage and find the one file it adds, retaining both handles until
/// the caller is ready to inspect the file bytes.
///
/// Storage construction mints no estate UUID, so this function has no
/// `estate_uuid.is_some()` assertion; the integration tests' `provision_sqlite`
/// (tests/integration/new_estate_posture_tests/support/provision.rs) has one. The end-to-end
/// tests `gate_a_encrypted_posture_writes_ciphertext_default_estate` and
/// `gate_b_plaintext_posture_writes_plaintext_without_key` in
/// tests/integration/new_estate_posture_tests/gate_a.rs and gate_b.rs carry it through the
/// full provision. If either leaves the provision path, the assertion moves with it.
pub(crate) fn make_sqlite_storage(
    admin: &EstateAdmin,
    estates: &Path,
) -> (String, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let before = estate_file_ids(estates);
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::Sqlite, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("construct SQLite storage");
    let added: Vec<String> =
        estate_file_ids(estates).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 1, "one provision adds one .sqlite file, got {added:?}");
    (added.into_iter().next().expect("one added file"), store, storage)
}

/// The file the admin plane gives an estate: `<estates-dir>/<file id>.sqlite`.
pub(crate) fn estate_file(estates: &Path, file_id: &str) -> PathBuf {
    estates.join(format!("{file_id}.sqlite"))
}

/// The file ids of the estate files directly in `estates`, sorted: the `.sqlite` files whose stem
/// is a uuid. A provision can also write a `<file id>.queue.sqlite` sidecar, which is not an estate
/// file. A missing directory holds none.
fn estate_file_ids(estates: &Path) -> Vec<String> {
    let mut ids: Vec<String> = match std::fs::read_dir(estates) {
        Ok(entries) => entries
            .filter_map(|e| {
                let name = e.expect("read the estates directory").file_name().into_string().ok()?;
                let stem = name.strip_suffix(".sqlite")?;
                uuid::Uuid::parse_str(stem).ok().map(|_| stem.to_string())
            })
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read the estates directory {}: {e}", estates.display()),
    };
    ids.sort();
    ids
}

pub(crate) fn read_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The estate file is ciphertext: its first 16 bytes are not the plaintext SQLite header.
pub(crate) fn assert_ciphertext(path: &Path) {
    let bytes = read_bytes(path);
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    assert_ne!(&bytes[..16], SQLITE_MAGIC, "{} is plaintext, not ciphertext", path.display());
}

/// The estate file is plaintext SQLite: its first 16 bytes are the SQLite header.
pub(crate) fn assert_plaintext(path: &Path) {
    let bytes = read_bytes(path);
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    assert_eq!(&bytes[..16], SQLITE_MAGIC, "{} is not plaintext SQLite", path.display());
}

/// The estates directory's key file is a regular file of 32 bytes.
pub(super) fn assert_directory_key(estates: &Path) {
    let path = install_key_path(estates);
    let meta = std::fs::symlink_metadata(&path)
        .unwrap_or_else(|e| panic!("the key file {} must exist: {e}", path.display()));
    assert!(meta.file_type().is_file(), "{} must be a regular file", path.display());
    assert_eq!(read_bytes(&path).len(), 32, "the install key is 32 bytes");
}

/// Nothing sits at the key path: no file, no link, no directory.
pub(crate) fn assert_no_directory_key(estates: &Path) {
    let path = install_key_path(estates);
    assert_eq!(
        std::fs::symlink_metadata(&path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key may be written at {}",
        path.display()
    );
}
