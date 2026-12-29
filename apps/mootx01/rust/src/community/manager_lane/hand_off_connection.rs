//! `hand_off_connection`: what a lane listener does with each accepted
//! connection: serve it on its own thread while a slot is free, else answer
//! busy. Nothing here logs a request, a token or a body.
//!
//! No unit test file: it acts on a live socket. The integration test
//! tests/integration/community_manager_lane/manager_lane_listener.rs covers an
//! admitted, answered request; no test covers the busy answer or admission at
//! the socket. Its pure parts are tested where they live:
//! manager_lane_admission_tests.rs and busy_response_tests.rs.

use super::busy_response::busy_response;
use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_admission::ManagerLaneAdmission;
use super::serve_connection::serve_connection;
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// The busy answer's write may wait 1 second, so a client that does not
/// read cannot stall the accept thread.
const BUSY_SEND_TIMEOUT: Duration = Duration::from_secs(1);

/// Takes an admission slot and serves `stream` on a new thread, which frees
/// the slot when done, with `write_deadline` bounding the answer's write.
/// With every slot taken, answers 503 `busy` with `Retry-After: 1` and
/// closes the connection without reading any of it; the answer is skipped
/// when the write timeout cannot be set. A thread that cannot start frees
/// its slot and closes the connection. The request deadline counts from
/// this call, made as soon as the connection is accepted.
pub(super) fn hand_off_connection(
    stream: TcpStream,
    admission: &Arc<ManagerLaneAdmission>,
    route: &Arc<dyn Fn(&LaneHttpRequest) -> LaneHttpResponse + Send + Sync>,
    write_deadline: Duration,
) {
    let accepted_at = Instant::now();
    if !admission.admit() {
        if stream.set_write_timeout(Some(BUSY_SEND_TIMEOUT)).is_ok() {
            let _ = busy_response().write_to(&mut &stream);
        }
        return;
    }
    let slot = Arc::clone(admission);
    let route = Arc::clone(route);
    let spawned = thread::Builder::new().name("manager-lane-connection".into()).spawn(move || {
        serve_connection(stream, accepted_at, route.as_ref(), write_deadline);
        slot.release();
    });
    if spawned.is_err() {
        admission.release();
    }
}
