// `Case`: one test's scratch root, catalog seam, control socket and serial lock.

use std::path::PathBuf;
use std::sync::MutexGuard;

use genius_locus_kit::coordinator::EstateLifetime;
use genius_locus_kit::estate_catalog::EstateCatalog;
use moot_mgr::estate_admin::EstateAdmin;
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::ResidentHostConfig;
use moot_mgr::NewEstatePostureSource;

use super::TOKEN;
use crate::serial;

/// One test's world: a scratch root that the catalog seam points at, and the serial lock.
/// Dropping it resets the seam, deletes the scratch root and the control socket, and only
/// then releases the lock.
pub(crate) struct Case {
    pub(crate) root: PathBuf,
    socket: String,
    _serial: MutexGuard<'static, ()>,
}

impl Case {
    /// Take the serial lock, make an empty scratch root, and point the catalog seam at it.
    pub(crate) fn new(tag: &str) -> Self {
        let serial = serial::global_lock();
        let root = std::env::temp_dir().join(format!("moot-mgr-posture-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create the scratch root");
        let socket = crate::common::control_socket_path(tag);
        EstateCatalog::set_configuration_directory_override(Some(root.clone()));
        Case { root, socket, _serial: serial }
    }

    /// The estates directory the admin plane and the host write into. Not created here.
    pub(crate) fn estates(&self) -> PathBuf {
        self.root.join("estates")
    }

    pub(crate) fn estates_str(&self) -> String {
        self.estates().to_string_lossy().into_owned()
    }

    /// The backup folder that a bare `EstateAdmin` and a memberwise host use: a sibling of
    /// the estates directory, so no test writes a record into the user's home.
    pub(crate) fn backup(&self) -> PathBuf {
        self.root.join("estates.key-backup")
    }

    /// An admin engine from the bare constructor, `EstateAdmin::new`, with the posture named.
    /// This is not the production host's engine: that one takes the host's backup choice,
    /// the product location `InstallKeyBackup::platform_default()`. The bare engine's backup
    /// folder is its sibling `<estates>.key-backup` (`backup()`), and its identity folder also
    /// sits beside the scratch estates directory, so no test writes into the user's home.
    /// new_estate_posture_shipping_tests.rs drives the production host's own engine.
    // R-326 / S-359: test estates are ephemeral, so no durable identity is written.
    pub(crate) fn admin(&self, posture: NewEstatePostureSource) -> EstateAdmin {
        EstateAdmin::new(self.estates_str(), self.root.join("estates.identity"))
            .with_lifetime(EstateLifetime::Ephemeral)
            .with_posture_source(posture)
    }

    /// A memberwise host config over this case's directories, with the posture named.
    pub(crate) fn host_config(&self, posture: NewEstatePostureSource) -> ResidentHostConfig {
        self.host_config_at(self.estates_str(), posture)
    }

    pub(crate) fn host_config_at(&self, estates: impl Into<String>, posture: NewEstatePostureSource) -> ResidentHostConfig {
        let mut config = ResidentHostConfig::new(
            ManagerConfig::new(
                format!("{}/stats.sqlite", self.root.display()),
                7 * 24 * 60 * 60,
                3600,
            ),
            0,
            TOKEN,
            self.socket.clone(),
            estates,
        );
        config.posture_source = posture;
        config
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        EstateCatalog::set_install_tree_home_override(None);
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
