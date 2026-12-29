// codechi:test zit
//! Stop waits for accepted requests (K-682, S-127; K-683): a verb held inside dispatch.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::support::{lifecycle_channel_with, request_on_thread, EVENT_WAIT, HOLD_SAFETY_BOUND};
use crate::control_channel::ControlChannel;
use crate::http_read_api::ControlSeam;

// ── stop waits for accepted requests (K-682, S-127) ───────────────────────
//
// A monitoring verb is held inside the real `apply_control` by the test-only
// `ControlSeam`. Dispatch entry is reported on the event channel, so the test knows
// the request is inside the dispatcher, not merely waiting on the manager mutex.
// The accept loop reports each finished connection, and the joining observer reports
// the real accept-thread join, so all of these share one ordered channel.

/// How long a stop that must wait is watched for an early return. This is the one
/// bounded negative check; the ordering claims rest on the events, not on this window.
#[cfg(unix)]
const HELD_STOP_WINDOW: Duration = Duration::from_millis(300);

/// What the held-dispatch twins observe, in the order it happens.
#[cfg(unix)]
#[derive(Debug, PartialEq, Eq)]
enum LifecycleEvent {
    /// The accept thread is inside `apply_control` for this request path.
    DispatchEntered(String),
    /// The accept loop finished serving one connection: `serve` returned. No reply or
    /// close is guaranteed: a failed read sends none, and write errors are ignored.
    ConnectionServed,
    /// The real accept thread was joined, observed through its join handle.
    AcceptThreadExited,
    /// A `stop()` call returned to its caller.
    StopReturned,
}

/// A started channel whose accepted requests are held inside dispatch until
/// `release` is called. Drop releases the hold first and then stops the channel, so a
/// failed assertion cannot leave the accept thread parked in `apply_control`.
#[cfg(unix)]
struct HeldChannel {
    channel: Arc<ControlChannel>,
    socket: String,
    release_tx: Option<mpsc::Sender<()>>,
}

#[cfg(unix)]
impl HeldChannel {
    /// Let the held request proceed. Dropping the sender disconnects the hold.
    fn release(&mut self) {
        self.release_tx.take();
    }
}

#[cfg(unix)]
impl Drop for HeldChannel {
    fn drop(&mut self) {
        self.release();
        self.channel.stop();
    }
}

/// A started channel over a real `HttpReadApi` with an open store. Each dispatch entry
/// is reported on `events` and then held until `HeldChannel::release`.
#[cfg(unix)]
fn held_channel(events: mpsc::Sender<LifecycleEvent>) -> HeldChannel {
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let entered = events.clone();
    let served = events;
    let seam = ControlSeam {
        on_dispatch_entry: Box::new(move |path: &str| {
            let _ = entered.send(LifecycleEvent::DispatchEntered(path.to_string()));
            let _ = release_rx.lock().unwrap().recv_timeout(HOLD_SAFETY_BOUND);
        }),
        on_control_served: Box::new(move || {
            let _ = served.send(LifecycleEvent::ConnectionServed);
        }),
    };
    let (channel, socket) = lifecycle_channel_with(Some(seam), true);
    channel.start().expect("start the held accept thread");
    HeldChannel {
        channel: Arc::new(channel),
        socket,
        release_tx: Some(release_tx),
    }
}

/// Watch the real accept thread's join, as `observe_accept_thread_exit` does, but report
/// the exit on the shared event channel. `stop()` joins this observer, so the event is
/// sent before any stop returns.
#[cfg(unix)]
fn observe_accept_thread_exit_on(channel: &ControlChannel, events: mpsc::Sender<LifecycleEvent>) {
    let mut slot = channel.accept_thread.lock().unwrap();
    let accept_thread = slot.take().expect("start must install the accept thread handle");
    *slot = Some(std::thread::spawn(move || {
        accept_thread.join().expect("accept thread must exit without panic");
        let _ = events.send(LifecycleEvent::AcceptThreadExited);
    }));
}

/// Call `stop()` on its own thread. Its return is reported on `events`.
#[cfg(unix)]
fn stop_on_thread(channel: &Arc<ControlChannel>, events: mpsc::Sender<LifecycleEvent>) -> JoinHandle<()> {
    let channel = Arc::clone(channel);
    std::thread::spawn(move || {
        channel.stop();
        let _ = events.send(LifecycleEvent::StopReturned);
    })
}

/// Wait, bounded, until a `stop()` is inside its join. `stop` clears `running` as its
/// first statement and then holds the accept-thread slot through the join, so both
/// observations show that a stop has entered and is waiting.
#[cfg(unix)]
fn wait_until_stop_is_joining(channel: &ControlChannel) {
    let deadline = Instant::now() + EVENT_WAIT;
    while channel.running.load(Ordering::SeqCst) {
        assert!(Instant::now() < deadline, "stop() never cleared the running flag");
        std::thread::sleep(Duration::from_millis(1));
    }
    while !matches!(
        channel.accept_thread.try_lock(),
        Err(std::sync::TryLockError::WouldBlock)
    ) {
        assert!(Instant::now() < deadline, "stop() never took the accept-thread join slot");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Assert that no lifecycle event arrives within `HELD_STOP_WINDOW`: nothing may finish
/// while the request is held.
#[cfg(unix)]
fn assert_no_event_within_window(events: &mpsc::Receiver<LifecycleEvent>) {
    match events.recv_timeout(HELD_STOP_WINDOW) {
        Err(mpsc::RecvTimeoutError::Timeout) => {}
        other => panic!("nothing may finish while the request is held, got {other:?}"),
    }
}

/// Take the next lifecycle event, bounded by `EVENT_WAIT`.
#[cfg(unix)]
fn next_event(events: &mpsc::Receiver<LifecycleEvent>) -> LifecycleEvent {
    events
        .recv_timeout(EVENT_WAIT)
        .expect("the next lifecycle event must arrive within the bound")
}

/// The verb the held-dispatch twins send. The store is open, so this is a real
/// monitoring verb with a real reply.
#[cfg(unix)]
const HELD_VERB_LINE: &[u8] = b"/api/control/monitoring/off\n";

/// The reply the held verb must produce: sorted keys, compact JSON, newline-terminated.
#[cfg(unix)]
const HELD_VERB_REPLY: &str = "{\"detail\":\"monitoring: OFF\",\"ok\":true}\n";

/// K-682 (S-127): `stop()` returns only after an accepted request has finished. The
/// request is held inside the real dispatcher. While it is held the stop must not
/// return. Once released, the reply must be written and the connection closed before
/// the accept thread exits, and the stop must return only after that exit.
#[cfg(unix)]
#[test]
fn stop_waits_for_accepted_request_reply() {
    let (events_tx, events) = mpsc::channel();
    let mut held = held_channel(events_tx.clone());
    observe_accept_thread_exit_on(&held.channel, events_tx.clone());
    let client = request_on_thread(&held.socket, HELD_VERB_LINE);
    assert_eq!(
        next_event(&events),
        LifecycleEvent::DispatchEntered("/api/control/monitoring/off".to_string()),
        "the accepted verb must be inside the real dispatcher before the stop"
    );

    let stopper = stop_on_thread(&held.channel, events_tx.clone());
    wait_until_stop_is_joining(&held.channel);
    assert_no_event_within_window(&events);

    held.release();
    assert_eq!(
        next_event(&events),
        LifecycleEvent::ConnectionServed,
        "the reply must be written and the connection closed before the accept thread exits"
    );
    assert_eq!(next_event(&events), LifecycleEvent::AcceptThreadExited);
    assert_eq!(
        next_event(&events),
        LifecycleEvent::StopReturned,
        "stop() must return only after the accepted request finished"
    );
    stopper.join().expect("the stopper thread must not panic");
    let reply = client
        .join()
        .expect("the client thread must not panic")
        .expect("the client must read the reply and then the server's close");
    assert_eq!(reply, HELD_VERB_REPLY);
}

/// K-683 pairing of the Swift `concurrentStopsWaitForAcceptThreadExit`: two concurrent
/// stops both return only after the accept thread has exited. Both are issued while a
/// request is held, so each must also wait for that request's reply and close.
#[cfg(unix)]
#[test]
fn concurrent_stops_wait_for_accept_thread_exit() {
    let (events_tx, events) = mpsc::channel();
    let mut held = held_channel(events_tx.clone());
    observe_accept_thread_exit_on(&held.channel, events_tx.clone());
    let client = request_on_thread(&held.socket, HELD_VERB_LINE);
    assert_eq!(
        next_event(&events),
        LifecycleEvent::DispatchEntered("/api/control/monitoring/off".to_string()),
        "the accepted verb must be inside the real dispatcher before the stops"
    );

    let first = stop_on_thread(&held.channel, events_tx.clone());
    let second = stop_on_thread(&held.channel, events_tx.clone());
    wait_until_stop_is_joining(&held.channel);
    assert_no_event_within_window(&events);

    held.release();
    assert_eq!(next_event(&events), LifecycleEvent::ConnectionServed);
    assert_eq!(
        next_event(&events),
        LifecycleEvent::AcceptThreadExited,
        "the first event after the held reply must be the accept thread's exit"
    );
    assert_eq!(
        next_event(&events),
        LifecycleEvent::StopReturned,
        "the first concurrent stop returned before the accept thread exited"
    );
    assert_eq!(
        next_event(&events),
        LifecycleEvent::StopReturned,
        "the second concurrent stop returned before the accept thread exited"
    );
    first.join().expect("the first stopper thread must not panic");
    second.join().expect("the second stopper thread must not panic");
    let reply = client
        .join()
        .expect("the client thread must not panic")
        .expect("the client must read the reply and then the server's close");
    assert_eq!(reply, HELD_VERB_REPLY);
}
