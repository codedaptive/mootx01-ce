// The start instant, scratch directories, and the memberwise config with its backup folder.

use std::path::Path;
use std::sync::Mutex;

use genius_locus_kit::coordinator::EstateLifetime;
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::ResidentHostConfig;
use moot_mgr::EstateAdmin;

pub(crate) const NOW: f64 = 1_700_000_000.0;

pub(crate) fn scratch(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("moot-mgr-key-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_string_lossy().into_owned()
}

// R-326 / S-359: test estates are ephemeral, so no durable identity is written.
pub(crate) fn make_admin_ephemeral(admin: &Mutex<EstateAdmin>, scratch: &Path) {
    let mut admin = admin.lock().unwrap();
    let placeholder = EstateAdmin::new(
        scratch.join("unused-estates").to_string_lossy().into_owned(),
        scratch.join("unused-identity"),
    );
    let taken = std::mem::replace(&mut *admin, placeholder);
    *admin = taken.with_lifetime(EstateLifetime::Ephemeral);
}

pub(crate) fn cfg(dir: &str, tag: &str) -> ResidentHostConfig {
    ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 7 * 24 * 60 * 60, 3600),
        0,
        "0123456789abcdef0123456789abcdef",
        crate::common::control_socket_path(tag),
        format!("{dir}/estates"),
    )
}

pub(crate) fn backup_folder(config: &ResidentHostConfig) -> std::path::PathBuf {
    match config.install_key_backup.as_ref().unwrap() {
        persistence_kit::InstallKeyBackup::Directory(p) => p.clone(),
        #[allow(unreachable_patterns)]
        other => panic!("tests use the folder form, got {other:?}"),
    }
}
