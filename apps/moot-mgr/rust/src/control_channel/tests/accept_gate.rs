// codechi:test zit
//! Requests held between accept and serve (K-714): a complete line before close, and stop.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::io::Write;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use super::support::{lifecycle_channel_with, request_on_thread, EVENT_WAIT, HOLD_SAFETY_BOUND};
use crate::control_channel::ControlChannel;
#[cfg(unix)]
use crate::control_socket_path::control_socket_path;
use crate::estate_admin::EstateAdmin;
use crate::http_read_api::{ControlSeam, HttpReadApi};
use crate::manager::MootManager;
use crate::manager_config::ManagerConfig;

/// The reply the real dispatcher writes for `/api/control/monitoring/on`: sorted keys,
/// compact JSON, newline-terminated.
#[cfg(unix)]
const MONITORING_ON_REPLY: &str = "{\"detail\":\"monitoring: ON\",\"ok\":true}\n";

/// A started channel held between accept and serve until `release`.
/// Drop releases the gate first and then stops the channel, so a failed assertion cannot
/// leave the accept thread parked for the rest of the test binary.
#[cfg(unix)]
struct AcceptGatedChannel {
    channel: Arc<ControlChannel>,
    gate_tx: Option<mpsc::Sender<()>>,
}

#[cfg(unix)]
impl AcceptGatedChannel {
    /// Let the parked accept thread continue. Dropping the sender disconnects the gate.
    fn release(&mut self) {
        self.gate_tx.take();
    }
}

#[cfg(unix)]
impl Drop for AcceptGatedChannel {
    fn drop(&mut self) {
        self.release();
        self.channel.stop();
    }
}

/// Wait, bounded, until `running` is clear. `stop()` clears it as its first statement, so
/// this returns as soon as a stop has begun. It spins with `yield_now` and never sleeps.
#[cfg(unix)]
fn wait_until_running_is_clear(channel: &ControlChannel) {
    let deadline = Instant::now() + EVENT_WAIT;
    while channel.running.load(Ordering::SeqCst) {
        assert!(Instant::now() < deadline, "stop() never cleared the running flag");
        std::thread::yield_now();
    }
}

#[cfg(unix)]
#[test]
fn complete_line_written_before_client_close_is_dispatched() {
    let id: String = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
    let root = std::env::temp_dir().join(format!("mm-eof-{id}"));
    std::fs::create_dir_all(&root).expect("scratch dir");
    let socket = control_socket_path("eof");
    let store = root.join("stats.sqlite").to_string_lossy().into_owned();
    let mut manager = MootManager::with_daemon_base(ManagerConfig::new(store, 100_000, 3600), None);
    manager.start().expect("open the stats store");
    let manager = Arc::new(Mutex::new(manager));
    assert!(manager.lock().unwrap().is_monitoring().expect("read monitoring state"));
    let admin = Arc::new(Mutex::new(EstateAdmin::new(
        root.join("estates").to_string_lossy().into_owned(),
        root,
    )));
    let api = HttpReadApi::new(Arc::clone(&manager), admin, 0, "test-token-0123456789".to_string(), 0.0);
    let channel = ControlChannel::new(Arc::new(api), socket.clone());
    let (parked_tx, parked) = mpsc::channel::<()>();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate_rx = Mutex::new(gate_rx);
    // Hold serving until the complete request is buffered and the client has closed.
    channel.set_accept_hook(Arc::new(move || {
        let _ = parked_tx.send(());
        let _ = gate_rx.lock().unwrap().recv_timeout(HOLD_SAFETY_BOUND);
    }));
    channel.start().expect("start the accept thread");
    let mut gated = AcceptGatedChannel {
        channel: Arc::new(channel),
        gate_tx: Some(gate_tx),
    };

    let mut client = std::os::unix::net::UnixStream::connect(&socket).expect("connect to control socket");
    parked.recv_timeout(EVENT_WAIT).expect("accept thread must park before serving");
    client.write_all(b"/api/control/monitoring/off\n").expect("write the complete request");
    drop(client);
    gated.release();
    gated.channel.stop();

    assert!(
        !manager.lock().unwrap().is_monitoring().expect("read monitoring state"),
        "a complete request written before client close must turn monitoring OFF"
    );
}

/// K-714: `stop()` serves a connection the accept thread accepted before it cleared
/// `running`. The accept thread is parked in the accept hook, which runs right after
/// `accept` returns and before serving. The test stops the channel while the
/// thread is parked, checks that neither dispatch nor stop has completed, then releases
/// the gate. The accepted request must reach dispatch, the client must read the real
/// monitoring-on reply, and the test joins the stopper thread.
///
/// Timing: a run that drops the accepted connection unread never dispatches. Its dispatch
/// receive then waits the full `EVENT_WAIT` bound (about 5 s) once before the test fails.
/// A run that serves the connection returns at once.
#[cfg(unix)]
#[test]
fn stop_serves_connection_held_between_accept_and_serve() {
    let (dispatch_tx, dispatched) = mpsc::channel::<String>();
    let seam = ControlSeam {
        on_dispatch_entry: Box::new(move |path: &str| {
            let _ = dispatch_tx.send(path.to_string());
        }),
        on_control_served: Box::new(|| {}),
    };
    let (channel, socket) = lifecycle_channel_with(Some(seam), true);
    let (parked_tx, parked) = mpsc::channel::<()>();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate_rx = Mutex::new(gate_rx);
    channel.set_accept_hook(Arc::new(move || {
        let _ = parked_tx.send(());
        // The bound keeps a failed test from parking the accept thread forever.
        let _ = gate_rx.lock().unwrap().recv_timeout(HOLD_SAFETY_BOUND);
    }));
    channel.start().expect("start the accept thread");
    let mut gated = AcceptGatedChannel {
        channel: Arc::new(channel),
        gate_tx: Some(gate_tx),
    };

    let client = request_on_thread(&socket, b"/api/control/monitoring/on\n");
    // A UDS connect succeeds against the backlog before `accept` runs, so the client's
    // connect and write do not prove acceptance. The hook's event does.
    parked
        .recv_timeout(EVENT_WAIT)
        .expect("the accept thread must accept the connection and park in the hook");

    let stop_channel = Arc::clone(&gated.channel);
    let stopper = std::thread::spawn(move || stop_channel.stop());
    wait_until_running_is_clear(&gated.channel);
    assert_eq!(
        dispatched.try_recv(),
        Err(mpsc::TryRecvError::Empty),
        "nothing may dispatch while the accept thread is held between accept and serve"
    );
    assert!(
        !stopper.is_finished(),
        "stop must not return while an accepted request is held before serving"
    );

    gated.release();
    let reply = client.join().expect("the client thread must not panic");
    let entered = dispatched.recv_timeout(EVENT_WAIT);
    assert_eq!(
        entered,
        Ok("/api/control/monitoring/on".to_string()),
        "the connection accepted before stop must reach dispatch; the client read {reply:?}"
    );
    assert_eq!(
        reply.expect("the client must read the reply and then the server's close"),
        MONITORING_ON_REPLY
    );
    stopper.join().expect("the stopper thread must not panic");
}
