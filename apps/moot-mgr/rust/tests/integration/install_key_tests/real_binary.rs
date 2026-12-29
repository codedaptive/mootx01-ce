// R-36 and R-79 through the real `moot-mgr serve` binary with a fresh HOME.

use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use super::support::{assert_backup_holds, scratch, ScratchGuard, ServeChild};
use crate::common;

/// R-36 (MOOT_MGR_SPEC §12, Start order), the required test, through the real entry point. `moot-mgr serve` runs
/// with a fresh HOME and the environment a user's shell would set, and no
/// memberwise config. The first start finds no key and no backup, so it creates
/// both and serves. The estates directory and the backup folder are resolved by
/// the same rules the binary uses: `<HOME>/.local/share/mootx01/moot-mgr/estates`
/// for the key, `<HOME>/.mootx01-key-backup` for the backup.
#[cfg(unix)]
#[test]
fn fresh_home_serve_creates_the_install_key_and_serves() {
    let home = PathBuf::from(scratch("home-fresh"));
    let socket = common::control_socket_path("fresh");
    let mut child = ServeChild::spawn(&home, &socket);
    let port = child.wait_until_serving(Duration::from_secs(60));
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    assert!(
        TcpStream::connect_timeout(&addr, Duration::from_secs(5)).is_ok(),
        "the read-API must accept connections on {addr}"
    );
    child.stop();

    // The configuration directory the binary resolves when XDG_DATA_HOME is unset
    // and HOME is the scratch home. The closure answers no platform variable,
    // so the expected path does not depend on the developer's own environment.
    let config_dir =
        moot_product_identity::storage::configuration_directory_from(home.clone(), |_| None);
    let key_path =
        persistence_kit::install_key_path(&config_dir.join("moot-mgr").join("estates"));
    let key_meta =
        std::fs::symlink_metadata(&key_path).expect("the first start must create the key file");
    assert!(key_meta.file_type().is_file(), "the key must be a regular file, not a link");
    let key = std::fs::read(&key_path).unwrap();
    assert_eq!(key.len(), 32, "the install key is 32 bytes");
    assert_backup_holds(&home.join(".mootx01-key-backup"), &key);
    let _ = std::fs::remove_dir_all(&home);
}

/// The stderr line the resident host prints when a start recreates an absent
/// key file from its backup record (R-79 (MOOT_MGR_SPEC §12, Start order)). The line continues
/// with the key path, then `from its existing backup in`, then the backup.
#[cfg(unix)]
const RESTORE_NOTICE: &str = "moot-mgr: restored the estate key file ";

/// R-79 (MOOT_MGR_SPEC §12, Start order) through the real `moot-mgr serve` binary, with K-6
/// (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1) behind the restore. Three serves
/// share one HOME:
/// 1. A fresh HOME. The first serve creates the key, so it restores nothing and
///    prints no restore notice.
/// 2. `db.key` is deleted and the backup record stays under HOME. The second
///    serve restores the key from that record and prints the notice exactly once.
///    The notice names the key path and the backup record. The key file is back,
///    with the same bytes.
/// 3. `db.key` is present. The third serve loads it and restores nothing, so it
///    prints no notice.
#[cfg(unix)]
#[test]
fn serve_restoring_an_absent_key_file_says_so_once() {
    let home = PathBuf::from(scratch("home-restore"));
    let _scratch = ScratchGuard(home.clone());
    // The same resolution as `fresh_home_serve_creates_the_install_key_and_serves`:
    // the configuration directory under the scratch HOME, with no platform variable.
    let config_dir =
        moot_product_identity::storage::configuration_directory_from(home.clone(), |_| None);
    let key_path =
        persistence_kit::install_key_path(&config_dir.join("moot-mgr").join("estates"));
    let backup = persistence_kit::InstallKeyBackup::Directory(home.join(".mootx01-key-backup"));

    let mut first = ServeChild::spawn(&home, &common::control_socket_path("rs1"));
    first.wait_until_serving(Duration::from_secs(60));
    first.stop();
    assert!(
        !first.transcript.contains(RESTORE_NOTICE),
        "a fresh start creates the key and restores nothing: {}",
        first.transcript
    );
    let original = std::fs::read(&key_path).expect("the first serve creates the key file");
    assert_eq!(original.len(), 32, "the install key is 32 bytes");

    std::fs::remove_file(&key_path).expect("delete db.key; the backup record stays under HOME");
    let mut second = ServeChild::spawn(&home, &common::control_socket_path("rs2"));
    second.wait_until_serving(Duration::from_secs(60));
    second.stop();
    assert_eq!(
        second.transcript.matches(RESTORE_NOTICE).count(),
        1,
        "a restore from the backup prints the notice exactly once; stderr:\n{}",
        second.transcript
    );
    let line = second
        .transcript
        .lines()
        .find(|l| l.contains(RESTORE_NOTICE))
        .expect("the notice line is in the transcript");
    let key_text = key_path.display().to_string();
    assert!(line.contains(&key_text), "the notice names the key path {key_text}: {line}");
    assert!(line.contains("from its existing backup in"), "the notice names the source: {line}");
    assert!(
        line.contains(&format!("{backup:?}")),
        "the notice names the backup record {backup:?}: {line}"
    );
    assert_eq!(
        std::fs::read(&key_path).expect("the restore recreates db.key"),
        original,
        "the restored key file holds the backed-up key"
    );

    let mut third = ServeChild::spawn(&home, &common::control_socket_path("rs3"));
    third.wait_until_serving(Duration::from_secs(60));
    third.stop();
    assert!(
        !third.transcript.contains(RESTORE_NOTICE),
        "a start that loads db.key restores nothing: {}",
        third.transcript
    );
    assert_eq!(
        std::fs::read(&key_path).expect("db.key is still present"),
        original,
        "the third start loads the key unchanged"
    );
}

