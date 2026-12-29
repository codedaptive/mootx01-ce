//! `setup_control_listener`: the setup-control port's listener, the lane's
//! own listener (`ManagerLaneListener::with_route`) answering through a
//! `SetupControlRouter`. So it binds the literal 127.0.0.1 on an
//! OS-assigned port and has the lane's admission cap (16, then 503 `busy`),
//! 10 s read timeout and 15 s request deadline. A failed listener prints its
//! own stderr line, not the lane's.
//!
//! No unit test file: it only builds the listener; everything it adds acts
//! on a live socket and the port file, so its tests are integration tests
//! (Nagatha's). They should show, through `start` and `stop`:
//! - the bound address is 127.0.0.1 and `manager-lane-setup.port` holds the
//!   bound port as digits and a newline, owner-only;
//! - `POST /manager/setup-window/challenge` then `POST
//!   /manager/setup-window/open` with the file's value answers 200 with a
//!   code, over the socket;
//! - a 17th concurrent connection is answered 503 `busy`;
//! - a request not whole within 15 s is closed unanswered;
//! - `stop` removes the port file.

use super::lane_http_request::LaneHttpRequest;
use super::manager_lane_listener::ManagerLaneListener;
use super::setup_control_port_file_name::SETUP_CONTROL_PORT_FILE_NAME;
use super::setup_control_router::SetupControlRouter;
use std::path::Path;
use std::sync::Arc;

/// A listener for `router` whose port file is `manager-lane-setup.port` in
/// `port_file_directory` (`mootx01 serve` passes
/// `EstateCatalog::configuration_directory()` through manager_lane_run.rs).
/// It is not started.
pub fn setup_control_listener(router: Arc<SetupControlRouter>, port_file_directory: &Path) -> ManagerLaneListener {
    ManagerLaneListener::with_route(
        Arc::new(move |request: &LaneHttpRequest| router.route(request)),
        port_file_directory.join(SETUP_CONTROL_PORT_FILE_NAME),
        "manager lane setup-control port: listener failed; down until the daemon restarts",
    )
}
