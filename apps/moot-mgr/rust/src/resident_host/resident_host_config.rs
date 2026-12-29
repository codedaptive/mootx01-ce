use crate::manager_config::ManagerConfig;
use crate::new_estate_posture::NewEstatePostureSource;

/// Configuration for the resident host: the manager config plus the host's own
/// network surfaces.
#[derive(Debug, Clone)]
pub struct ResidentHostConfig {
    /// The manager (store + retention) configuration.
    pub manager: ManagerConfig,
    /// TCP port for the loopback HTTP read-API (0 = OS-assigned, handy for tests).
    pub http_port: u16,
    /// Bearer token gating the HTTP control surface. Must be >= 16 chars to be
    /// honoured (see `HttpReadApi::is_authorized`).
    pub control_token: String,
    /// Unix socket path (bound, then chmod'd to 0600 before listen); Windows derives a pipe name from it.
    pub control_socket_path: String,
    /// Directory under which the admin plane creates SQLite-backed estate stores.
    pub estates_directory: String,
    /// Folder for federating identity keys at `<folder>/<estate uuid>.key`,
    /// separate from the estates directory. InMemory estates never touch it.
    pub identity_folder: std::path::PathBuf,
    /// Whether `http_port` was explicitly requested (env/flag). Explicit means
    /// exact — a busy port fails. When false (the built-in default), `start`
    /// hunts upward from `http_port` to the first bindable port (spec §12).
    pub http_port_explicit: bool,
    /// Where to maintain the §12 `mgr.port` file, or `None` to maintain none.
    /// The production `from_environment` path passes `default_port_file_path`;
    /// memberwise (test/embedded) hosts pass `None` or a scratch path, so
    /// parallel tests never touch the live machine's port file.
    pub port_file: Option<std::path::PathBuf>,
    /// Override for the HTTP concurrency cap. `None` means use the default
    /// (`MAX_LOOPBACK_CONNECTIONS` / `MOOT_MGR_HTTP_MAX_CONNECTIONS` env var).
    /// Set only in tests that need precise cap control.
    pub http_max_connections: Option<usize>,
    /// Per-host daemon-base test seam, forwarded to the manager. `None` keeps
    /// `daemon_client::resolved_addr()` on each proxy call. `Some` is used verbatim;
    /// an invalid or unreachable base degrades without falling back.
    pub daemon_base: Option<String>,
    /// Where the install key's backup record lives (R-12, MOOT_MGR_SPEC §12, Start order; K-5, docs/reference/ESTATEENCRYPTION_SPEC.md §8.1). `None` means the
    /// product location, `InstallKeyBackup::platform_default()` (the registry on
    /// Windows, `$HOME/.mootx01-key-backup` elsewhere), which `from_environment`
    /// uses. The start loads the key from here first. Under an encrypted posture it
    /// creates a first key, and writes its record, only when the load is unrecoverable
    /// and nothing is at the key path (R-36, MOOT_MGR_SPEC §12, Start order); under a
    /// plaintext posture it creates none. The admin engine uses the same location for
    /// the keys its encrypted creates obtain, resolving the product location only when
    /// one is needed. Memberwise (test/embedded) hosts name a folder beside the estates
    /// directory, so no start writes a record into the user's home.
    pub install_key_backup: Option<persistence_kit::InstallKeyBackup>,
    /// Where the host and its admin engine read the posture of a NEW SQLite estate from
    /// (R-298, MOOT_MGR_SPEC §12 and §16). `from_environment` selects
    /// `NewEstatePostureSource::DefaultEstate` and reads nothing itself; the start and each
    /// create then read the encryption setting of the catalog record named `default` (S-222,
    /// not the active estate) as it is at that moment. Memberwise
    /// (test/embedded) hosts are encrypted (`NewEstatePostureSource::Encrypted`), which
    /// reads no catalog, so a test's outcome does not depend on the machine's own
    /// configuration directory.
    pub posture_source: NewEstatePostureSource,
}
