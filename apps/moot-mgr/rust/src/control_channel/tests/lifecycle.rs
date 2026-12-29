// codechi:test zit
//! Accept-thread lifecycle (K-619): stop joins the thread, survives path changes, repeats and restarts.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::io::{Read, Write};
use std::sync::Arc;

use super::support::{lifecycle_channel_with, EVENT_WAIT};
use crate::control_channel::ControlChannel;

// ── accept-thread lifecycle (K-619) ───────────────────────────────────────
//
// Observe the real accept thread's termination with its JoinHandle. The test installs
// a joining observer in the same private handle slot, so the production stop() still
// performs its normal join. The notification is sent only after the real thread joins;
// no socket disappearance or captured-state reference count stands in for thread exit.
#[cfg(unix)]
fn observe_accept_thread_exit(channel: &ControlChannel) -> std::sync::mpsc::Receiver<()> {
    let mut slot = channel.accept_thread.lock().unwrap();
    let accept_thread = slot.take().expect("start must install the accept thread handle");
    let (exited, observed_exit) = std::sync::mpsc::channel();
    *slot = Some(std::thread::spawn(move || {
        accept_thread.join().expect("accept thread must exit without panic");
        let _ = exited.send(());
    }));
    observed_exit
}

/// A control channel with no seam and no store, for the unheld lifecycle tests.
#[cfg(unix)]
fn lifecycle_channel() -> (ControlChannel, String) {
    lifecycle_channel_with(None, false)
}

/// Send one request line and wait on the server's close to end the reply. The server
/// bounds its request read with `CONTROL_READ_DEADLINE`, measured when `serve` starts,
/// and drops the stream on every exit of `serve`, ending the reply at that close.
/// The read deadline does not bound the whole request: a server that accepts but never
/// closes would hang this test rather than fail it; the run's job limit catches that regression.
#[cfg(unix)]
fn uds_round_trip(socket: &str, line: &[u8]) -> String {
    let mut stream = std::os::unix::net::UnixStream::connect(socket)
        .expect("connect to the accept thread's socket");
    stream.write_all(line).expect("write the request line");
    let mut reply = String::new();
    stream.read_to_string(&mut reply).expect("read the reply to the server's close");
    reply
}

/// Stops the channel when a test ends, including after a failed assertion, so a failing
/// test cannot leave an accept thread running for the rest of the test binary.
#[cfg(unix)]
struct StopOnDrop(ControlChannel);

#[cfg(unix)]
impl std::ops::Deref for StopOnDrop {
    type Target = ControlChannel;
    fn deref(&self) -> &ControlChannel {
        &self.0
    }
}

#[cfg(unix)]
impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.stop();
    }
}

/// `stop()` returns only after the accept thread has exited. The thread was accepting
/// before the stop: a request sent over the socket was answered.
#[cfg(unix)]
#[test]
fn stop_returns_only_after_accept_thread_exits() {
    let (channel, socket) = lifecycle_channel();
    let channel = StopOnDrop(channel);
    channel.start().expect("start the accept thread");
    assert_eq!(
        Arc::strong_count(&channel.running),
        2,
        "start retains one running-flag clone for its thread; the UDS reply below proves execution"
    );
    assert!(
        uds_round_trip(&socket, b"/api/control/bogus\n").contains("unknown control verb"),
        "the started accept thread must be accepting connections"
    );

    let exited = observe_accept_thread_exit(&channel);
    channel.stop();

    assert_eq!(
        exited.try_recv(),
        Ok(()),
        "stop() must return only after the real accept thread's join completed"
    );
    assert!(
        channel.accept_thread.lock().unwrap().is_none(),
        "stop() must take the join handle it joined"
    );
}

/// The Swift twin retains a renamed original listener as a proven rescue path.
/// Exercise the same missing/rebound pathname states here without changing the
/// nonblocking Rust production loop. Observe the actual accept-thread join and
/// bound the stop attempt independently of cleanup, not by the test runner timeout.
///
/// Both waits use `EVENT_WAIT`. A correct stop's accept loop leaves at its next idle
/// check, one 20 ms sleep apart; a stop stuck in accept never finishes on its own. The
/// wait only sends a broken stop to the rescue instead of hanging, and its size is a
/// margin over scheduling, not a bound: completion runs through three OS threads
/// (stopper, joining observer, accept loop). Measured 2026-10-29, host at load
/// average 75 to 100 on 18 cores: a stop took at most 180 ms, with or without 36
/// threads spinning in the same process.
#[cfg(unix)]
fn assert_stop_after_socket_path_mutation(rebound: bool) {
    use std::os::unix::net::{UnixListener, UnixStream};
    let (channel, socket) = lifecycle_channel();
    let channel = Arc::new(channel);
    channel.start().expect("start the original listener");
    assert!(
        uds_round_trip(&socket, b"/api/control/bogus\n").contains("unknown control verb"),
        "the channel must answer before pathname mutation"
    );
    let retained = format!("{socket}.saved");
    std::fs::rename(&socket, &retained).expect("retain the original listener pathname");
    assert!(
        uds_round_trip(&retained, b"/api/control/bogus\n").contains("unknown control verb"),
        "the retained pathname must reach the original listener before rescue is trusted"
    );
    let replacement = if rebound {
        Some(UnixListener::bind(&socket).expect("bind an unrelated replacement listener"))
    } else {
        None
    };
    let exited = observe_accept_thread_exit(&channel);
    let (completed, observed_stop) = std::sync::mpsc::channel();
    let stopper = std::thread::spawn(move || {
        channel.stop();
        let _ = completed.send(());
    });
    let independent = observed_stop.recv_timeout(EVENT_WAIT).is_ok();
    if !independent {
        // Do not close a captured live descriptor. The pre-stop UDS reply proved
        // this retained path reaches the listener, even if the public path changed.
        // The rescue client closes at once, as the Swift twin's does. The accept loop
        // serves what it accepts inline, so a rescue left connected and silent would
        // hold that serve, and so the join, for the whole CONTROL_READ_DEADLINE (2 s)
        // read; closed, the read sees end of file and the serve returns at once. The
        // wait then covers one accept, an empty serve and the join, not the deadline
        // (measured 2026-10-29 with a blocking accept standing in for a broken stop:
        // 2.0 s from the rescue to the join with the client held, under 1 ms closed).
        drop(UnixStream::connect(&retained).expect("connect the proven rescue path"));
        observed_stop.recv_timeout(EVENT_WAIT)
            .expect("stop must complete after rescue, without an unbounded cleanup join");
    }
    assert_eq!(exited.try_recv(), Ok(()), "stop must observe the actual accept-thread join");
    // The notification is the stopper's last action, so its join has no request
    // work left to wait for. The accept-thread completion above is the contract.
    stopper.join().expect("stopper must return without panic");
    drop(replacement);
    let _ = std::fs::remove_file(&socket);
    let _ = std::fs::remove_file(&retained);
    assert!(independent, "stop must complete independently of its socket pathname; rebound={rebound}");
}

#[cfg(unix)]
#[test]
fn stop_completes_after_socket_path_disappears() {
    assert_stop_after_socket_path_mutation(false);
}

#[cfg(unix)]
#[test]
fn stop_completes_after_socket_path_is_rebound() {
    assert_stop_after_socket_path_mutation(true);
}

/// `stop()` is idempotent: a stop before any start, and a second stop after a stop, both
/// return without panic, and neither leaves a thread behind.
#[cfg(unix)]
#[test]
fn repeated_stop_is_safe() {
    let (channel, _socket) = lifecycle_channel();
    let channel = StopOnDrop(channel);
    channel.stop();
    assert_eq!(Arc::strong_count(&channel.running), 1, "a stop before start has no thread");

    channel.start().expect("start the accept thread");
    let exited = observe_accept_thread_exit(&channel);
    channel.stop();
    assert_eq!(exited.try_recv(), Ok(()), "the first stop must complete the join");
    channel.stop();
    assert!(channel.accept_thread.lock().unwrap().is_none());
}

/// A restart after a stop starts a new accept thread, and the next stop joins that thread
/// too, so the cycle repeats cleanly.
#[cfg(unix)]
#[test]
fn restart_stop_cycle_joins_each_accept_thread() {
    let (channel, socket) = lifecycle_channel();
    let channel = StopOnDrop(channel);
    channel.start().expect("first start");
    let first_exit = observe_accept_thread_exit(&channel);
    channel.stop();
    assert_eq!(
        first_exit.try_recv(),
        Ok(()),
        "the first stop must join the first accept thread"
    );

    channel.start().expect("restart");
    assert_eq!(
        Arc::strong_count(&channel.running),
        2,
        "restart retains a fresh running-flag clone; the UDS reply below proves execution"
    );
    assert!(
        uds_round_trip(&socket, b"/api/control/bogus\n").contains("unknown control verb"),
        "the restarted accept thread must be accepting connections"
    );

    let second_exit = observe_accept_thread_exit(&channel);
    channel.stop();
    assert_eq!(
        second_exit.try_recv(),
        Ok(()),
        "the second stop must join the restarted accept thread"
    );
}
