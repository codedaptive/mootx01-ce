//! Shared setup for the accept-thread tests: the channel builder, the request thread and the wait bounds.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::control_channel::ControlChannel;
#[cfg(unix)]
use crate::control_socket_path::control_socket_path;
use crate::estate_admin::EstateAdmin;
use crate::http_read_api::{ControlSeam, HttpReadApi};
use crate::manager::MootManager;
use crate::manager_config::ManagerConfig;

/// Bound on each wait for a real event. A failed wait is an assertion failure, not a hang.
#[cfg(unix)]
pub(crate) const EVENT_WAIT: Duration = Duration::from_secs(5);

/// Safety bound on the dispatch hold. The test releases the hold itself, or drops it
/// while unwinding; this only keeps an abandoned hold from parking the accept thread.
#[cfg(unix)]
pub(crate) const HOLD_SAFETY_BOUND: Duration = Duration::from_secs(10);

/// A control channel over a fresh UDS path, with a real `HttpReadApi` behind it. The
/// verbs the unheld tests send are refused before any store access, so no store is
/// opened. `store_open` opens the store, which a monitoring verb needs for its real
/// reply. `seam`, when given, is installed before the API is shared.
#[cfg(unix)]
pub(crate) fn lifecycle_channel_with(seam: Option<ControlSeam>, store_open: bool) -> (ControlChannel, String) {
    let id: String = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
    let root = std::env::temp_dir().join(format!("mm-lc-{id}"));
    std::fs::create_dir_all(&root).expect("scratch dir");
    let socket = control_socket_path("lc");
    let store = root.join("stats.sqlite").to_string_lossy().into_owned();
    let mut manager = MootManager::with_daemon_base(ManagerConfig::new(store, 100_000, 3600), None);
    if store_open {
        manager.start().expect("open the stats store");
    }
    let manager = Arc::new(Mutex::new(manager));
    let admin = Arc::new(Mutex::new(EstateAdmin::new(
        root.join("estates").to_string_lossy().into_owned(),
        root.clone(),
    )));
    let api = HttpReadApi::new(
        manager,
        admin,
        0,
        "test-token-0123456789".to_string(),
        0.0,
    );
    let api = match seam {
        Some(seam) => api.with_control_seam(seam),
        None => api,
    };
    (ControlChannel::new(Arc::new(api), socket.clone()), socket)
}

/// Send one request line from its own thread and return the reply read through the
/// server's close. The read timeout turns a server that never closes into an error.
#[cfg(unix)]
pub(crate) fn request_on_thread(socket: &str, line: &'static [u8]) -> JoinHandle<std::io::Result<String>> {
    let socket = socket.to_string();
    std::thread::spawn(move || {
        let mut stream = std::os::unix::net::UnixStream::connect(&socket)?;
        stream.set_read_timeout(Some(EVENT_WAIT))?;
        stream.write_all(line)?;
        let mut reply = String::new();
        stream.read_to_string(&mut reply)?;
        Ok(reply)
    })
}
