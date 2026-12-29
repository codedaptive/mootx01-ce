use std::collections::HashMap;

use crate::manager_config::ManagerConfig;
use crate::new_estate_posture::NewEstatePostureSource;

use super::{
    default_port_file_path, ResidentHostConfig, CONTROL_SOCKET_ENV_KEY, CONTROL_TOKEN_ENV_KEY,
    CONTROL_TOKEN_FILE_NAME, DEFAULT_HTTP_PORT, ESTATES_DIR_ENV_KEY, HTTP_PORT_ENV_KEY,
};

impl ResidentHostConfig {
    /// Memberwise constructor (used by tests).
    pub fn new(
        manager: ManagerConfig,
        http_port: u16,
        control_token: impl Into<String>,
        control_socket_path: impl Into<String>,
        estates_directory: impl Into<String>,
    ) -> Self {
        let estates_directory: String = estates_directory.into();
        ResidentHostConfig {
            manager,
            http_port,
            control_token: control_token.into(),
            control_socket_path: control_socket_path.into(),
            estates_directory: estates_directory.clone(),
            identity_folder: std::path::PathBuf::from(format!("{estates_directory}.identity")),
            // Memberwise construction (tests, embedders) is an explicit choice
            // of port: exact bind, no hunting, no §12 port file.
            http_port_explicit: true,
            port_file: None,
            http_max_connections: None,
            daemon_base: None,
            // A sibling of the estates directory (not inside it: the admin
            // plane owns that folder's contents). Dies with the scratch
            // directory a test or embedder keeps both under.
            install_key_backup: Some(persistence_kit::InstallKeyBackup::Directory(
                std::path::PathBuf::from(format!("{estates_directory}.key-backup")),
            )),
            posture_source: NewEstatePostureSource::Encrypted,
        }
    }

    /// Resolve a resident-host config from the environment, reusing
    /// `ManagerConfig::from_environment` for the store/retention parts. The
    /// control socket and estates dir default next to the store file. The control
    /// token comes from `MOOT_MGR_CONTROL_TOKEN`, else from `control.token` in the
    /// store directory. If both are empty, the HTTP control surface is disabled;
    /// the control channel, gated by its own OS permissions, still works.
    pub fn from_environment() -> Self {
        // Read without panicking on a variable that is not valid UTF-8 (see
        // `manager_config::environment_map`).
        let env: HashMap<String, String> = crate::manager_config::environment_map();
        let manager = ManagerConfig::from_environment_map(&env, None);
        let store_dir = std::path::Path::new(&manager.store_path)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let http_port_explicit = env.contains_key(HTTP_PORT_ENV_KEY)
            && env
                .get(HTTP_PORT_ENV_KEY)
                .map(|s| !s.is_empty())
                .unwrap_or(false);
        let http_port = env
            .get(HTTP_PORT_ENV_KEY)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(DEFAULT_HTTP_PORT);
        let control_token = env
            .get(CONTROL_TOKEN_ENV_KEY)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| read_default_control_token(&store_dir).unwrap_or_default());
        let control_socket_path = env.get(CONTROL_SOCKET_ENV_KEY).cloned().unwrap_or_else(|| {
            store_dir
                .join("control.sock")
                .to_string_lossy()
                .into_owned()
        });
        let estates_directory = env.get(ESTATES_DIR_ENV_KEY).cloned().unwrap_or_else(|| {
            store_dir.join("estates").to_string_lossy().into_owned()
        });
        ResidentHostConfig {
            manager,
            http_port,
            control_token,
            control_socket_path,
            estates_directory,
            identity_folder: genius_locus_kit::EstateCatalog::configuration_directory()
                .join(moot_product_identity::storage::IDENTITY_FOLDER),
            http_port_explicit,
            port_file: Some(default_port_file_path()),
            // Production hosts always read the cap from the env var (handled
            // inside HttpReadApi::new). No override at this layer.
            http_max_connections: None,
            daemon_base: None,
            // The product backup location, resolved at `start` and at an encrypted create.
            install_key_backup: None,
            // A production host's new estates follow the owner's choice for the catalog record
            // named `default` (S-222).
            posture_source: NewEstatePostureSource::DefaultEstate,
        }
    }
}

fn read_default_control_token(store_dir: &std::path::Path) -> Option<String> {
    let token = std::fs::read_to_string(store_dir.join(CONTROL_TOKEN_FILE_NAME)).ok()?;
    let token = token.trim().to_string();
    if token.is_empty() { None } else { Some(token) }
}
