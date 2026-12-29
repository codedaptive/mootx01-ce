//! `manager_lane_accept_thread`: starts a `ManagerLaneListener`'s accept loop on its
//! own thread, and handles the loop's end when the listener fails.
//!
//! No unit test file: the thread accepts on a live socket and removes the
//! port file. The integration test
//! tests/integration/community_manager_lane/manager_lane_listener.rs covers a
//! request answered through it and its end on stop; no test covers a failed
//! listener's port-file removal or its stderr line.

use super::super::accept_loop::accept_loop;
use super::super::hand_off_connection::hand_off_connection;
use super::super::lane_http_request::LaneHttpRequest;
use super::super::lane_http_response::LaneHttpResponse;
use super::super::manager_lane_admission::ManagerLaneAdmission;
use std::fs;
use std::io::{self, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Runs the accept loop over `listener` until `stop` is raised or the
/// listener fails, handing each connection to `route` under `admission`,
/// with `write_deadline` bounding each answer's write.
///
/// A failed listener takes its port file with it, so no client (moot-mgr, or
/// the setup command) reads a port nothing answers on. `failed` is set after
/// the removal: a `start()` that sees it writes its own port file after this
/// one is gone. The daemon starts each listener once, so a failed one stays
/// down until the daemon restarts; `failure_line` goes to stderr to say so,
/// each listener with its own line.
// Each argument is moved into the spawned thread; a struct would only bundle
// them for this one call from `ManagerLaneListener::launch`.
#[allow(clippy::too_many_arguments)]
pub(super) fn manager_lane_accept_thread(
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
    admission: Arc<ManagerLaneAdmission>,
    route: Arc<dyn Fn(&LaneHttpRequest) -> LaneHttpResponse + Send + Sync>,
    port_file: PathBuf,
    failure_line: &'static str,
    write_deadline: Duration,
) -> io::Result<JoinHandle<()>> {
    thread::Builder::new().name("manager-lane-accept".into()).spawn(move || {
        let broken =
            accept_loop(&listener, &stop, |stream| hand_off_connection(stream, &admission, &route, write_deadline));
        drop(listener);
        if broken {
            let _ = fs::remove_file(&port_file);
            failed.store(true, Ordering::Release);
            let _ = writeln!(io::stderr(), "{failure_line}");
        }
    })
}
