//! `serve_connection`: how a lane listener answers one admitted connection.
//! Nothing here logs a request, a token or a body.
//!
//! No unit test file: everything here acts on a live socket (read and write
//! timeouts, shutdown, the deadline timers). The integration tests in
//! tests/integration/community_manager_lane/ cover an answered request
//! (manager_lane_listener.rs) and the write deadline
//! (manager_lane_write_deadline.rs); no test covers the read timeout or the
//! request deadline. Its pure parts are tested where they live:
//! deadline_remaining_tests.rs, connection_phase_lock_tests.rs,
//! read_lane_request_tests.rs and lane_http_response_tests.rs.

use super::connection_phase_lock::ConnectionPhaseLock;
use super::deadline_remaining::deadline_remaining;
use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::read_lane_request::read_lane_request;
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// How long one read of a connection may wait for bytes, so a client that
/// connects and sends nothing cannot hold a slot indefinitely.
const RECEIVE_TIMEOUT: Duration = Duration::from_secs(10);

/// Reads one request, routes it, answers once and closes the connection
/// (by dropping it). A request that is unreadable, or whose headers stop for
/// `RECEIVE_TIMEOUT`, is closed unanswered; a body that stops that long is
/// cut short and answered 413 by the route. When the read timeout or the
/// read timer cannot be set up, the connection is closed unread; when the
/// write timeout or the write timer cannot be set up, it is closed
/// unanswered.
///
/// Two deadlines bound the connection; the time the route takes is bounded
/// by neither. The read timer shuts the socket down if the read has not
/// returned 15 seconds after `accepted_at` (deadline_remaining.rs), so the
/// read sees end of input; time spent waiting for a connection thread
/// counts. Headers cut off that way close the connection unanswered. A body
/// cut off that way comes back truncated, and the 413 goes to a shut socket,
/// so the client sees no answer either way. The write timer shuts the socket
/// down if the answer is still being written `write_deadline` (the
/// listener's, 15 seconds unless set) after the route returned it, and each
/// write call also gives up after that long without progress (the socket's
/// write timeout), so the client gets a cut answer and the slot is freed.
pub(super) fn serve_connection(
    stream: TcpStream,
    accepted_at: Instant,
    route: &(dyn Fn(&LaneHttpRequest) -> LaneHttpResponse + Send + Sync),
    write_deadline: Duration,
) {
    let lock = Arc::new(ConnectionPhaseLock::default());
    if stream.set_read_timeout(Some(RECEIVE_TIMEOUT)).is_err() {
        return;
    }
    let read_lock = Arc::clone(&lock);
    let Some(cancel_read_timer) = start_deadline(&stream, deadline_remaining(accepted_at.elapsed()), move |timer_stream| {
        read_lock.shut_down_if_reading(|| {
            let _ = timer_stream.shutdown(Shutdown::Both);
        });
    }) else {
        return;
    };
    let request = read_lane_request(&mut &stream);
    lock.mark_read_done();
    drop(cancel_read_timer);
    let Some(request) = request else { return };
    let answer = route(&request);
    if stream.set_write_timeout(Some(write_deadline)).is_err() {
        return;
    }
    lock.begin_writing();
    let write_lock = Arc::clone(&lock);
    let Some(cancel_write_timer) = start_deadline(&stream, write_deadline, move |timer_stream| {
        write_lock.shut_down_if_writing(|| {
            let _ = timer_stream.shutdown(Shutdown::Both);
        });
    }) else {
        return;
    };
    // A client gone, or cut off by the write deadline, before the answer is
    // whole is not an error the lane reports.
    let _ = answer.write_to(&mut &stream);
    lock.mark_write_done();
    drop(cancel_write_timer);
}

/// Starts a deadline timer on its own thread; it runs `action` on its own
/// clone of the socket once `wait` has passed. Dropping the returned sender
/// cancels it. `None` when the socket cannot be shared with the timer or the
/// thread cannot start.
fn start_deadline(
    stream: &TcpStream,
    wait: Duration,
    action: impl FnOnce(&TcpStream) + Send + 'static,
) -> Option<Sender<()>> {
    let timer_stream = stream.try_clone().ok()?;
    let (cancel, cancelled) = mpsc::channel::<()>();
    thread::Builder::new()
        .name("manager-lane-deadline".into())
        .spawn(move || {
            if cancelled.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                action(&timer_stream);
            }
        })
        .ok()?;
    Some(cancel)
}
