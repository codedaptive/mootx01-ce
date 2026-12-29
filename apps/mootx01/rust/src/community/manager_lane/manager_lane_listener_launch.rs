//! `ManagerLaneListener::launch`: binds the listener, writes the port file and
//! starts the accept thread for `start`.
//!
//! No unit test file: it binds a live socket and writes the port file. The
//! integration test tests/integration/community_manager_lane/manager_lane_listener.rs
//! covers it through start, stop and a restart.

use super::manager_lane_accept_thread::manager_lane_accept_thread;
use super::super::manager_lane_file_error::ManagerLaneFileError;
use super::super::port_file_text::port_file_text;
use super::super::write_owner_only_atomically::write_owner_only_atomically;
use super::{ManagerLaneListener, Running};
use std::fs;
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

impl ManagerLaneListener {
    pub(super) fn launch(&self) -> Result<Running, ManagerLaneFileError> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| ManagerLaneFileError::io("bind", &error))?;
        let port = listener.local_addr().map_err(|error| ManagerLaneFileError::io("local address", &error))?.port();
        write_owner_only_atomically(&self.port_file, port_file_text(port).as_bytes())?;
        let stop_raised = Arc::new(AtomicBool::new(false));
        let listener_failed = Arc::new(AtomicBool::new(false));
        match manager_lane_accept_thread(
            listener,
            Arc::clone(&stop_raised),
            Arc::clone(&listener_failed),
            Arc::clone(&self.admission),
            Arc::clone(&self.route),
            self.port_file.clone(),
            self.failure_line,
            self.response_write_deadline,
        ) {
            Ok(thread) => Ok(Running { port, stop_raised, listener_failed, thread }),
            Err(error) => {
                let _ = fs::remove_file(&self.port_file);
                Err(ManagerLaneFileError::io("spawn", &error))
            }
        }
    }
}
