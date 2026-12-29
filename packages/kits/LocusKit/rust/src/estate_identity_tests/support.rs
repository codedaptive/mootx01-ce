// Test support for estate_identity_tests: helpers and key-store fakes; test code,
// held to the 300-line test limit.

use crate::drawer_store::DrawerStore;
use crate::drawer_store_sqlite::SqliteDrawerStore;
use crate::error::LocusKitError;
use crate::estate::tests::FakeStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_identity_key_store::EstateIdentityKeyStore;
use crate::estate_types::{EstateError, OwnerCredentials};
use base64::Engine;
use ed25519_dalek::SigningKey;
use persistence_kit::{BackendConfiguration, EstateConfiguration, InstallKeyBackup};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

/// Fixed clock for the SQLite-backed gates. The engines take `now` as a parameter.
const NOW: i64 = 1_700_000_000_000;

// MARK: - Helpers

pub(super) fn owner() -> OwnerCredentials {
    OwnerCredentials::new("identity-owner")
}

/// Base64 STANDARD of the 32-byte verifying key: the manifest's representation.
pub(super) fn public_b64(key: &SigningKey) -> String {
    base64::engine::general_purpose::STANDARD.encode(key.verifying_key().as_bytes())
}

/// A manifest-only `FakeStore` for `id`, kept as the concrete type (to arm its
/// `set_meta` seam) and as the trait object (to pass to `Estate`).
pub(super) fn fake_store(id: Uuid) -> (Arc<FakeStore>, Arc<dyn DrawerStore>) {
    let fake = Arc::new(FakeStore::new("v1.0", &id.to_string()));
    let dyn_store: Arc<dyn DrawerStore> = fake.clone();
    (fake, dyn_store)
}

/// The federating posture with an explicit identity folder.
pub(super) fn federating(folder: &Path) -> IdentityPosture {
    IdentityPosture::Federating {
        identity_folder: Some(folder.to_path_buf()),
    }
}

/// The error from a signing request that must be refused.
pub(super) fn signing_error(estate: &Estate) -> EstateError {
    match estate.signing_key() {
        Ok(_) => panic!("signing must be refused for this estate"),
        Err(e) => e,
    }
}

/// `<folder>/<uuid lowercase hyphenated>.key` (ESTATEENCRYPTION_SPEC § 8.2).
pub(super) fn key_file(folder: &Path, id: Uuid) -> PathBuf {
    folder.join(format!("{id}.key"))
}

/// Create `path` as an owner-only (0700) folder, the shape a real identity folder has.
pub(super) fn private_folder(path: &Path) {
    std::fs::create_dir_all(path).expect("create identity folder");
    #[cfg(unix)]
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
        .expect("chmod identity folder to 0700");
}

/// A plaintext-config SQLite open whose install-key backup is an explicit folder
/// inside the test's scratch directory. Without the explicit folder the open would
/// write a backup record into the user's home.
pub(super) fn open_sqlite(db: &Path, backup: &Path) -> Result<SqliteDrawerStore, LocusKitError> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(backup.to_path_buf()));
    SqliteDrawerStore::from_path_with_config(config, NOW, None)
}

/// Names and bytes of every entry in `dir`, sorted, for before/after comparison.
pub(super) fn snapshot_dir(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .expect("read directory")
        .map(|entry| {
            let entry = entry.expect("directory entry");
            (
                entry.file_name().to_string_lossy().into_owned(),
                std::fs::read(entry.path()).expect("read entry"),
            )
        })
        .collect();
    entries.sort();
    entries
}

/// An identity key store that refuses every call and counts them.
#[derive(Default)]
pub(super) struct FailingKeyStore {
    calls: AtomicUsize,
}

impl FailingKeyStore {
    fn refuse(&self) -> EstateError {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EstateError::IdentityKeyStore("forced failure".to_string())
    }

    pub(super) fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl EstateIdentityKeyStore for FailingKeyStore {
    fn load_private_key(&self, _estate_id: Uuid) -> Result<Option<SigningKey>, EstateError> {
        Err(self.refuse())
    }

    fn store_private_key(&self, _key: &SigningKey, _estate_id: Uuid) -> Result<(), EstateError> {
        Err(self.refuse())
    }

    fn delete_private_key(&self, _estate_id: Uuid) -> Result<(), EstateError> {
        Err(self.refuse())
    }
}

/// A competing opener publishes between the first load and the refused store.
pub(super) struct RaceRefusedKeyStore {
    pub(super) estate_id: Uuid,
    pub(super) reloaded: Option<SigningKey>,
    pub(super) loads: AtomicUsize,
    pub(super) stores: AtomicUsize,
}

impl EstateIdentityKeyStore for RaceRefusedKeyStore {
    fn load_private_key(&self, estate_id: Uuid) -> Result<Option<SigningKey>, EstateError> {
        assert_eq!(estate_id, self.estate_id, "load uses the estate UUID");
        match self.loads.fetch_add(1, Ordering::SeqCst) {
            0 => Ok(None),
            1 => Ok(self.reloaded.clone()),
            _ => panic!("unexpected extra load in the race script"),
        }
    }

    fn store_private_key(&self, _key: &SigningKey, estate_id: Uuid) -> Result<(), EstateError> {
        assert_eq!(estate_id, self.estate_id, "store uses the estate UUID");
        assert_eq!(self.loads.load(Ordering::SeqCst), 1, "load precedes store");
        assert_eq!(self.stores.fetch_add(1, Ordering::SeqCst), 0, "store once");
        Err(EstateError::IdentityKeyExists { estate_id })
    }

    fn delete_private_key(&self, _estate_id: Uuid) -> Result<(), EstateError> {
        panic!("a refused store must not delete the winning key");
    }
}
