//! `ManagerLaneListener`: the manager lane's loopback HTTP listener. It binds
//! 127.0.0.1 on an OS-assigned port, publishes the port in
//! `manager-lane.port`, and serves each connection once through a
//! `ManagerLaneRouter`; `with_route` takes any route, port file and failure
//! line, which is how the setup-control port (setup_control_listener.rs) is
//! served. The bind, port file and accept thread start are in
//! manager_lane_listener_launch.rs, the accept loop's thread in
//! manager_lane_accept_thread.rs, and the response write deadline in
//! with_response_write_deadline.rs. Nothing here logs a request, a token or a body.
//!
//! with_response_write_deadline_tests.rs covers the response write deadline
//! each constructor sets. Start, stop and the accept thread act on a live
//! socket and the port file: tests/integration/community_manager_lane/ covers
//! start, the port file, an answered request, stop and a restart
//! (manager_lane_listener.rs) and the write deadline (manager_lane_write_deadline.rs);
//! no test covers the read timeout, the request deadline, admission at the
//! socket or a stop racing a start. Its pure parts have their own tests:
//! port_file_text_tests.rs, manager_lane_admission_tests.rs,
//! connection_phase_lock_tests.rs.

use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_admission::ManagerLaneAdmission;
use super::manager_lane_file_error::ManagerLaneFileError;
use super::manager_lane_router::ManagerLaneRouter;
use std::fs;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;
use with_response_write_deadline::RESPONSE_WRITE_DEADLINE;

#[path = "manager_lane_accept_thread.rs"]
mod manager_lane_accept_thread;
#[path = "manager_lane_listener_launch.rs"]
mod manager_lane_listener_launch;
#[path = "with_response_write_deadline.rs"]
mod with_response_write_deadline;

/// Serves the lane on 127.0.0.1 while started.
pub struct ManagerLaneListener {
    route: Arc<dyn Fn(&LaneHttpRequest) -> LaneHttpResponse + Send + Sync>,
    port_file: PathBuf,
    /// The stderr line the accept thread prints when the listener fails.
    failure_line: &'static str,
    running: Mutex<Option<Running>>,
    admission: Arc<ManagerLaneAdmission>,
    /// Bounds each connection's answer write: the socket's write timeout and
    /// the write timer.
    response_write_deadline: Duration,
}

/// One started accept loop.
struct Running {
    port: u16,
    stop_raised: Arc<AtomicBool>,
    /// Set by the accept thread when the loop ended because the listener failed.
    listener_failed: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl ManagerLaneListener {
    /// The file, in the configuration directory, that holds the bound port
    /// as decimal digits and a newline.
    pub const PORT_FILE_NAME: &'static str = "manager-lane.port";
    /// At most 16 connections are served at once; one accepted past that is
    /// answered 503 `busy` and closed unread.
    pub const MAXIMUM_CONNECTIONS: usize = 16;

    /// A listener for `router` whose port file goes in `port_file_directory`
    /// (`mootx01 serve` passes `EstateCatalog::configuration_directory()`
    /// through manager_lane_run.rs).
    /// A failed listener prints Swift's line (ManagerLane/ManagerLaneListener+Launch.swift).
    pub fn new(router: Arc<ManagerLaneRouter>, port_file_directory: &Path) -> Self {
        Self::with_route(
            Arc::new(move |request: &LaneHttpRequest| router.route(request)),
            port_file_directory.join(Self::PORT_FILE_NAME),
            "manager lane: listener failed; lane down until the daemon restarts",
        )
    }

    /// A listener that answers each request through `route` and publishes
    /// its port in `port_file` (a full path), printing `failure_line` on
    /// stderr if the listener fails. The bind address, admission cap, read
    /// timeout, request deadline and busy answer are the lane's; the response
    /// write deadline is 15 seconds unless `with_response_write_deadline`
    /// sets it.
    pub fn with_route(
        route: Arc<dyn Fn(&LaneHttpRequest) -> LaneHttpResponse + Send + Sync>,
        port_file: PathBuf,
        failure_line: &'static str,
    ) -> Self {
        Self {
            route,
            port_file,
            failure_line,
            running: Mutex::new(None),
            admission: Arc::new(ManagerLaneAdmission::new(Self::MAXIMUM_CONNECTIONS)),
            response_write_deadline: RESPONSE_WRITE_DEADLINE,
        }
    }

    /// Binds 127.0.0.1 on an OS-assigned port, writes the port file
    /// atomically and owner-only, starts the accept loop and returns the
    /// port. While a loop is running, returns its port and starts nothing; a
    /// loop that ended because its listener failed is released and a new one
    /// is started. A failure after the bind closes the listener before the
    /// error is returned.
    pub fn start(&self) -> Result<u16, ManagerLaneFileError> {
        let mut current = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(previous) = current.take() {
            if !previous.listener_failed.load(Ordering::Acquire) {
                let port = previous.port;
                *current = Some(previous);
                return Ok(port);
            }
            // The thread has ended; joining only reaps it.
            let _ = previous.thread.join();
        }
        let running = self.launch()?;
        let port = running.port;
        *current = Some(running);
        Ok(port)
    }

    /// Stops the accept loop: raises the stop flag, wakes the blocked accept
    /// with one connection to the listener's own port, waits for the thread
    /// to end, then removes the port file. With nothing running it only
    /// removes the port file. A missing port file is the state wanted, so the
    /// removal's result is not checked.
    ///
    /// The `running` lock is held through the join and the removal, so a
    /// concurrent `start()` waits and its port file is written after this
    /// one is removed. Neither the accept thread nor a connection thread
    /// takes the lock, so the join cannot wait on it.
    pub fn stop(&self) {
        let mut current = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(running) = current.take() {
            running.stop_raised.store(true, Ordering::Release);
            // Refused when the loop has already ended; nothing to wake then.
            let _ = TcpStream::connect(("127.0.0.1", running.port));
            let _ = running.thread.join();
        }
        let _ = fs::remove_file(&self.port_file);
    }
}
