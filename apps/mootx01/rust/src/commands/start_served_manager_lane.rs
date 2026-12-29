//! `start_served_manager_lane`: the resident serve's manager lane, started
//! over the serve's dispatcher and stopped when that dispatcher's open lane
//! stops; built with `amk-community-hook`.
//!
//! It takes what `runtime::run_mounted_with` hands its `on_dispatcher`: the
//! dispatcher and the serve's `ManagerLaneCapability`, which opens the lane's
//! manager session (`AuthenticatedLane::manager_session(&ManagerLaneCapability)`).
//!
//! No test file of its own: it needs a real AriaMcpKit dispatcher, so any
//! test of it is an integration test, not a unit test. What it starts is
//! `ManagerLaneRun`, whose behaviour is integration.

use std::io::{self, Write};
use std::sync::Arc;
use std::thread;

use aria_mcp::community_handler::{CommunityToolHandler, ManagerLaneCapability};
use aria_mcp::dispatcher::Dispatcher;
use genius_locus_kit::EstateCatalog;

use crate::community::community_layout_dir::community_layout_dir;
use crate::community::manager_lane::{AriaLaneDispatch, DispatchManagerLaneBackend};
use crate::community::manager_lane_run::ManagerLaneRun;
use crate::community::setup_control_enabled::setup_control_enabled;

/// Starts the manager lane over `dispatcher`, its tools classified by
/// `handler` and its manager session opened with the serve's `capability`:
/// the verifier and setup challenge in `community_layout_dir()`, the port
/// files in the configuration directory, and the setup-control port
/// off the Mac only. A `manager-lane-stop` thread stops the run when the
/// dispatcher's stop signal closes; if that thread cannot start, one stderr
/// line says so and the run stops only when the caller stops it after serve
/// returns. The caller keeps the returned run to stop it then.
pub(crate) fn start_served_manager_lane(
    dispatcher: Arc<Dispatcher>,
    handler: Arc<dyn CommunityToolHandler>,
    capability: ManagerLaneCapability,
) -> Arc<ManagerLaneRun> {
    let signal = dispatcher.stop_signal();
    let run = Arc::new(ManagerLaneRun::start(
        Arc::new(DispatchManagerLaneBackend::new(AriaLaneDispatch::new(dispatcher, handler, capability))),
        &community_layout_dir(),
        &EstateCatalog::configuration_directory(),
        setup_control_enabled(cfg!(target_os = "macos")),
    ));
    let stopping = Arc::clone(&run);
    if let Err(error) = thread::Builder::new().name("manager-lane-stop".into()).spawn(move || {
        signal.wait();
        stopping.stop();
    }) {
        let _ = writeln!(io::stderr(), "manager lane: stop thread unavailable ({error}); the lane stops only when serve returns");
    }
    run
}
