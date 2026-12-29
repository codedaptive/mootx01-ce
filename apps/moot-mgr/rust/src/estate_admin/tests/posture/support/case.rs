// `Case`: the scratch root, catalog seam and control socket each posture test runs in.

use std::path::PathBuf;

use genius_locus_kit::estate_catalog::EstateCatalog;

use crate::control_socket_path::control_socket_path;
use crate::estate_admin::EstateAdmin;
use crate::manager_config::ManagerConfig;
use crate::resident_host::ResidentHostConfig;
use crate::NewEstatePostureSource;

/// The control token: 32 characters, over the 16-character minimum the control surface honours.
const TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// A scratch root for the calling thread's catalog seam and a host control socket.
/// No lock: catalog reads here are synchronous on this test thread; no lib test reads
/// the catalog from a worker thread.
pub(crate) struct Case {
    pub(crate) root: PathBuf,
    socket: String,
}

impl Case {
    /// Make an empty scratch root and point this thread's catalog seam at it.
    pub(crate) fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("moot-mgr-posture-unit-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create the scratch root");
        let socket = control_socket_path(tag);
        EstateCatalog::set_configuration_directory_override(Some(root.clone()));
        Case { root, socket }
    }

    /// The estates directory the admin plane and the host write into. Not created here.
    pub(crate) fn estates(&self) -> PathBuf {
        self.root.join("estates")
    }

    fn estates_str(&self) -> String {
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
    pub(crate) fn admin(&self, posture: NewEstatePostureSource) -> EstateAdmin {
        EstateAdmin::new(self.estates_str(), self.root.join("estates.identity"))
            .with_posture_source(posture)
    }

    /// A memberwise host config over this case's directories, with the posture named.
    pub(crate) fn host_config(&self, posture: NewEstatePostureSource) -> ResidentHostConfig {
        let mut config = ResidentHostConfig::new(
            ManagerConfig::new(
                format!("{}/stats.sqlite", self.root.display()),
                7 * 24 * 60 * 60,
                3600,
            ),
            0,
            TOKEN,
            self.socket.clone(),
            self.estates_str(),
        );
        config.posture_source = posture;
        config
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
