// resident_host.rs — the resident host for moot-mgr.
//
// The long-lived host is a single process that
//   1. Owns the MootManager (and therefore the ObserverSink stats store).
//   2. Owns the EstateAdmin engine (the admin/control plane).
//   3. Serves the loopback HTTP read-API (HttpReadApi, 127.0.0.1 only).
//   4. Exposes the gated control channel over a Unix domain socket (0600), or
//      over a named pipe on Windows.
//   5. Runs the retention loop on the configured cadence.
//
// This is the "two-plane" host: the read plane (HTTP) and the admin/control
// plane (UDS + token-gated HTTP control), kept separate by surface and by auth,
// both fed from the one owned store.
//
// ── Shape ─────────────────────────────────────────────────────────────────────
// The host is synchronous: it owns its manager and admin engine directly rather
// than as actors. It exposes `run_retention_tick(now)`, which the binary's serve
// loop calls on the configured cadence. That loop runs on the main thread
// (`run_serve` in `main.rs`). The clock boundary is the caller's: every tick
// takes `now` explicitly, so determinism holds.
// The HTTP listener and the control channel are owned by the host and started in
// `start`. Each one spawns its own accept thread from there.
//
// `ResidentHost` is declared here; every other item, and each `impl` block, lives in its
// own file under `resident_host/`, re-exported so every item is reachable as
// `crate::resident_host::X`.

use std::sync::{Arc, Mutex};

use crate::estate_admin::EstateAdmin;
use crate::manager::MootManager;

mod control_socket_env_key;
mod control_token_env_key;
mod control_token_file_name;
mod daemon_port_file_path;
mod default_http_port;
mod default_port_file_path;
mod estates_dir_env_key;
mod http_port_env_key;
mod hunt_range;
mod lock_memory_from_swap;
mod resident_host_accessors;
mod resident_host_config;
mod resident_host_config_constructors;
mod resident_host_config_private_paths;
mod resident_host_new;
mod resident_host_start;
mod resident_host_stop;

pub use control_socket_env_key::CONTROL_SOCKET_ENV_KEY;
pub use control_token_env_key::CONTROL_TOKEN_ENV_KEY;
pub use control_token_file_name::CONTROL_TOKEN_FILE_NAME;
pub use daemon_port_file_path::daemon_port_file_path;
pub use default_http_port::DEFAULT_HTTP_PORT;
pub use default_port_file_path::default_port_file_path;
pub use estates_dir_env_key::ESTATES_DIR_ENV_KEY;
pub use http_port_env_key::HTTP_PORT_ENV_KEY;
pub use hunt_range::HUNT_RANGE;
pub use resident_host_config::ResidentHostConfig;

/// The resident multi-plane host process for moot-mgr.
///
/// The manager + admin are shared behind an `Arc<Mutex<…>>` so the HTTP read-API
/// + control channel (which serve connections on dedicated threads) and the
/// retention tick can reach them through one serialized owner: the Mutex
/// serializes access to the open store.
pub struct ResidentHost {
    config: ResidentHostConfig,
    manager: Arc<Mutex<MootManager>>,
    admin: Arc<Mutex<EstateAdmin>>,
    start_instant_epoch: f64,
    api: Option<Arc<crate::http_read_api::HttpReadApi>>,
    control: Option<crate::control_channel::ControlChannel>,
    /// True only when `start()` wrote the §12 port file successfully. `stop()`
    /// removes the file only when this is set. The removal does not check the
    /// file's contents: a file another instance wrote over this path after our
    /// write is removed too.
    wrote_port_file: bool,
}
