// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// new_estate_posture_shipping_tests.rs — the new-estate posture through the two construction
// paths a caller gets without naming a posture source (R-298 amends S-209):
//   - `EstateAdmin::new`, whose posture source is `NewEstatePostureSource::Encrypted`;
//   - `ResidentHostConfig::from_environment`, the production host's configuration, whose
//     posture source is `NewEstatePostureSource::DefaultEstate`.
//
// The gates in new_estate_posture_tests.rs name the posture source on every engine and host.
// These tests name none: they build the engine and the host exactly as the shipped code does
// and drive the shipped entry points, `EstateAdmin::provision` and `ResidentHost::start`, so
// they pin what the defaults do. They use no posture API at all, only the constructors, the
// configuration's path fields and the custody files on disk.
//
// The production-host tests point the estate catalog at their own scratch directory through
// the test seam and hold the serial lock, as new_estate_posture_tests.rs does: the seam's
// fallback is process-wide and host worker threads read it. The bare-engine test does neither:
// its engine resolves posture Encrypted and reads no catalog.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use genius_locus_kit::coordinator::EstateLifetime;
use genius_locus_kit::estate_catalog::EstateCatalog;
use moot_mgr::estate_admin::EstateAdmin;
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};
use persistence_kit::{install_key_path, InstallKeyBackup};

use crate::new_estate_posture_tests::support::{
    estate_file, estate_file_ids, provision_sqlite, request, write_default_estate, CatalogState,
    HOST_NOW, NOW, SQLITE_MAGIC, TOKEN,
};
use crate::{common, serial};

/// One test's world: a scratch root and, for a production-host test, the serial lock with the
/// catalog seam pointed at the root. Dropping a locked case resets the seam, deletes the scratch
/// root and the control socket, and only then releases the lock. Dropping a bare case never
/// touches the seam, since a reset from an unlocked test could race a locked one.
struct Case {
    root: PathBuf,
    socket: String,
    serial: Option<MutexGuard<'static, ()>>,
}

impl Case {
    /// Take the serial lock, make an empty scratch root, and point the catalog seam at it.
    fn new(tag: &str) -> Self {
        let case = Self::scratch(tag, Some(serial::global_lock()));
        EstateCatalog::set_configuration_directory_override(Some(case.root.clone()));
        case
    }

    /// Make an empty scratch root with no serial lock and no catalog seam, for a bare engine
    /// that reads no catalog.
    fn bare(tag: &str) -> Self {
        Self::scratch(tag, None)
    }

    fn scratch(tag: &str, serial: Option<MutexGuard<'static, ()>>) -> Self {
        let root =
            std::env::temp_dir().join(format!("moot-mgr-shipping-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create the scratch root");
        let socket = common::control_socket_path(tag);
        Case { root, socket, serial }
    }

    /// The estates directory. Not created here.
    fn estates(&self) -> PathBuf {
        self.root.join("estates")
    }

    fn estates_str(&self) -> String {
        self.estates().to_string_lossy().into_owned()
    }

    /// The backup folder named for the production host, inside the scratch root, so no test
    /// writes a backup record into the user's home.
    fn host_backup(&self) -> PathBuf {
        self.root.join("host.key-backup")
    }

    /// The production host configuration, with every path but the control socket moved into the scratch root. Only
    /// the fields that name a place are replaced; the posture source stays as
    /// `from_environment` chose it.
    fn production_host_config(&self) -> ResidentHostConfig {
        let mut config = ResidentHostConfig::from_environment();
        config.manager = ManagerConfig::new(
            format!("{}/stats.sqlite", self.root.display()),
            7 * 24 * 60 * 60,
            3600,
        );
        config.http_port = 0;
        config.http_port_explicit = true;
        config.port_file = None;
        config.control_token = TOKEN.to_string();
        config.control_socket_path = self.socket.clone();
        config.estates_directory = self.estates_str();
        config.identity_folder = self.root.join("identity");
        config.install_key_backup = Some(InstallKeyBackup::Directory(self.host_backup()));
        config
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        if self.serial.is_some() {
            EstateCatalog::set_configuration_directory_override(None);
        }
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

// R-326 / S-359: test estates are ephemeral, so no durable identity is written.
fn make_admin_ephemeral(admin: &Mutex<EstateAdmin>, scratch: &Path) {
    let mut admin = admin.lock().unwrap();
    let placeholder = EstateAdmin::new(
        scratch.join("unused-estates").to_string_lossy().into_owned(),
        scratch.join("unused-identity"),
    );
    let taken = std::mem::replace(&mut *admin, placeholder);
    *admin = taken.with_lifetime(EstateLifetime::Ephemeral);
}

fn first_16_bytes(path: &Path) -> Vec<u8> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    bytes[..16].to_vec()
}

/// True when something is at `<estates>/db.key`: a file, a link or a directory.
fn key_path_is_occupied(estates: &Path) -> bool {
    std::fs::symlink_metadata(install_key_path(estates)).is_ok()
}

/// The entries of `folder`, or none when it does not exist.
fn entries(folder: &Path) -> Vec<PathBuf> {
    match std::fs::read_dir(folder) {
        Ok(read) => read.map(|e| e.expect("read a folder entry").path()).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read {}: {e}", folder.display()),
    }
}

// The bare engine's ciphertext storage construction test is in src/estate_admin/tests/bare_engine.rs,
// on make_storage.

/// `EstateAdmin::new` with no posture named, and a directory at `<estates>/db.key`. The key
/// cannot be obtained, so the provision is refused with the key-unavailable text, and no estate
/// file is written.
#[test]
fn bare_admin_engine_refuses_when_the_key_cannot_be_obtained() {
    let case = Case::bare("bare-refused");
    let estates = case.estates();
    std::fs::create_dir_all(install_key_path(&estates)).expect("a directory at the key path");
    let mut admin = EstateAdmin::new(case.estates_str(), case.root.join("identity"))
        .with_lifetime(EstateLifetime::Ephemeral);
    let result = admin.provision(&request("ShippingRefused", "SQLite"), NOW);
    drop(admin);

    let err = result.expect_err("an encrypted create with no obtainable key must be refused");
    let text = err.detail();
    assert!(text.starts_with("estate key unavailable: "), "{text}");
    assert!(text.ends_with("; no estate was created"), "{text}");
    assert!(estate_file_ids(&estates).is_empty(), "a refused create writes no estate file");
}

/// The production host configuration over a default estate that says plaintext. The start
/// loads the key only: with nothing at the key path it serves, and it creates no key and no
/// backup record.
#[test]
fn production_host_under_a_plaintext_default_estate_starts_without_creating_a_key() {
    let case = Case::new("host-start");
    write_default_estate(CatalogState::Plaintext);
    let mut host = ResidentHost::new(case.production_host_config(), HOST_NOW);
    host.start().expect("a plaintext default estate starts with no key");
    host.stop();
    drop(host);

    assert!(!key_path_is_occupied(&case.estates()), "a plaintext start must create no key");
    assert!(entries(&case.host_backup()).is_empty(), "a plaintext start writes no backup record");
}

/// The production host configuration over a default estate that says plaintext. After the
/// start, a SQLite estate provisioned through the host's own admin engine is plaintext SQLite,
/// and there is still no key.
#[test]
fn production_host_under_a_plaintext_default_estate_provisions_plaintext() {
    let case = Case::new("host-provision");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    let mut host = ResidentHost::new(case.production_host_config(), HOST_NOW);
    host.start().expect("a plaintext default estate starts with no key");
    let id = {
        let admin = host.admin_handle();
        make_admin_ephemeral(&admin, &case.root);
        let mut admin = admin.lock().unwrap();
        provision_sqlite(&mut admin, &estates, "ShippingHost")
    };
    host.stop();
    drop(host);

    assert_eq!(
        first_16_bytes(&estate_file(&estates, &id)),
        SQLITE_MAGIC.to_vec(),
        "the host's new SQLite estate must be plaintext under a plaintext default estate"
    );
    assert!(!key_path_is_occupied(&estates), "a plaintext provision must create no key");
}
