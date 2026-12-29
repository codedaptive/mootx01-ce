//! `ManagerLaneRun`: the manager lane and, off the Mac, its setup-control
//! port, started together over one gate and stopped together.
//!
//! No unit test file: `start` binds live sockets and writes port files, and
//! `stop` joins their accept threads; its behaviour is integration (Nagatha's
//! list). Its one decision, whether the setup-control port starts, is
//! `setup_control_enabled`, tested where it lives.

use crate::community::manager_lane::{
    os_random_bytes, setup_control_listener, FileVerifierStore, ManagerLaneBackend, ManagerLaneGate,
    ManagerLaneListener, ManagerLaneRouter, SetupChallenge, SetupControlRouter, PRODUCTION_ITERATIONS,
};
use crate::community::manager_lane_unavailable_line::manager_lane_unavailable_line;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

/// The listeners one `mootx01 serve` runs for the manager lane.
pub struct ManagerLaneRun {
    lane: ManagerLaneListener,
    setup: Option<ManagerLaneListener>,
}

impl ManagerLaneRun {
    /// Starts the lane over `backend`, its gate keeping the verifier in
    /// `FileVerifierStore::FILE_NAME` inside `layout_dir`, and its port file
    /// in `port_file_directory`. When `setup_control` is true, also starts
    /// the setup-control port over the same gate, its challenge file in
    /// `layout_dir`; building the challenge removes one left by an earlier
    /// run (P-6). The gate and the setup-control router share one clock; the
    /// gate and the setup challenge share one random source.
    ///
    /// Either listener that cannot start prints one stderr line and stays
    /// down; the other is unaffected. The lines carry only the
    /// `ManagerLaneFileError` (a call name and an errno), never a code,
    /// challenge, password or token.
    pub fn start(
        backend: Arc<dyn ManagerLaneBackend>,
        layout_dir: &Path,
        port_file_directory: &Path,
        setup_control: bool,
    ) -> Self {
        let random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync> = Arc::new(os_random_bytes);
        let clock: Arc<dyn Fn() -> SystemTime + Send + Sync> = Arc::new(SystemTime::now);
        let gate = Arc::new(ManagerLaneGate::new(
            Arc::new(FileVerifierStore::new(layout_dir.join(FileVerifierStore::FILE_NAME))),
            PRODUCTION_ITERATIONS,
            Arc::clone(&clock),
            Arc::clone(&random),
        ));
        let lane = ManagerLaneListener::new(Arc::new(ManagerLaneRouter::new(Arc::clone(&gate), backend)), port_file_directory);
        if let Err(error) = lane.start() {
            // The same bytes as Swift's `"manager lane unavailable: \(error)"`.
            let _ = writeln!(io::stderr(), "{}", manager_lane_unavailable_line("manager lane", &error));
        }
        let setup = if setup_control {
            start_setup_control(layout_dir, port_file_directory, gate, clock, random)
        } else {
            None
        };
        Self { lane, setup }
    }

    /// Stops the setup-control port, then the lane, removing their port
    /// files. A second call finds nothing running and only removes the port
    /// files again.
    pub fn stop(&self) {
        if let Some(setup) = &self.setup {
            setup.stop();
        }
        self.lane.stop();
    }
}

/// The started setup-control listener, or `None` after one stderr line when
/// its challenge or its listener cannot start.
fn start_setup_control(
    layout_dir: &Path,
    port_file_directory: &Path,
    gate: Arc<ManagerLaneGate>,
    clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
    random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>,
) -> Option<ManagerLaneListener> {
    let started = SetupChallenge::new(layout_dir, random).and_then(|challenge| {
        let router = SetupControlRouter::new(Arc::new(challenge), gate, clock);
        let listener = setup_control_listener(Arc::new(router), port_file_directory);
        listener.start().map(|_| listener)
    });
    match started {
        Ok(listener) => Some(listener),
        Err(error) => {
            let _ = writeln!(io::stderr(), "{}", manager_lane_unavailable_line("manager lane setup-control port", &error));
            None
        }
    }
}
