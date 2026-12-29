// Windows named-pipe twin of http_control_tests' stalled-client UDS gate.
// Registered only on Windows in main.rs; all state lives in a scratch directory.

use std::io::{self, ErrorKind, Read, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use interprocess::local_socket::{prelude::*, GenericNamespaced, Stream};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use crate::common;

#[test]
fn stalled_client_is_dropped_and_next_is_served() {
    let dir = std::env::temp_dir().join(format!("moot-mgr-windows-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let socket = dir.join("control.sock").to_string_lossy().into_owned();
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(dir.join("stats.sqlite").to_string_lossy().into_owned(), 100_000, 3600),
        0,
        "test-token-0123456789",
        socket.clone(),
        dir.join("estates").to_string_lossy().into_owned(),
    );
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, 1_700_000_000.0);
    host.start().expect("host must start");

    // Match the private windows_pipe_name in src/control_channel/bind_listener.rs: FNV-1a
    // over the configured path's UTF-8 bytes, rendered as sixteen hex digits.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in socket.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let pipe = format!("mootx01-mgr-{hash:016x}.sock");
    let mut stalled = Stream::connect(pipe.as_str().to_ns_name::<GenericNamespaced>().unwrap())
        .expect("connect stalled named pipe");
    stalled.write_all(b"/api/control/monitoring/on")
        .expect("write partial request");

    // Named pipes cannot set a receive timeout. Observe A on a worker in
    // nonblocking mode so the test can reclaim and drop the client after its
    // no-byte watchdog, rather than leaving a client read blocked indefinitely.
    stalled.set_nonblocking(true).expect("nonblocking client observer");
    let (release_a, release_a_rx) = mpsc::channel();
    let (observed_a, observed_a_rx) = mpsc::channel();
    let (returned_a, returned_a_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        loop {
            match stalled.read(&mut byte) {
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                outcome => {
                    let _ = observed_a.send(outcome);
                    break;
                }
            }
            // Wait on the release signal between probes, with a short tick
            // to observe any unexpected reply while client B is being served.
            match release_a_rx.recv_timeout(Duration::from_millis(10)) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => break,
            }
        }
        let _ = returned_a.send(stalled);
    });

    // The watchdog covers B's connect, write and read, so a single accept
    // thread stuck on A fails the test even if the next connect itself blocks.
    let (finished_b, result_b) = mpsc::channel();
    std::thread::spawn(move || {
        let reply = (|| -> io::Result<String> {
            let name = pipe.as_str().to_ns_name::<GenericNamespaced>()?;
            let mut next = Stream::connect(name)?;
            next.write_all(b"/api/control/monitoring/on\n")?;
            let mut reply = String::new();
            next.read_to_string(&mut reply)?;
            Ok(reply)
        })();
        let _ = finished_b.send(reply);
    });
    // Match the Unix clients' watchdog, well beyond the server's 2 s deadline.
    let reply = result_b.recv_timeout(Duration::from_secs(30))
        .expect("client B must be served within 30 s while A remains connected")
        .expect("client B request and reply");
    let response: serde_json::Value = serde_json::from_str(&reply)
        .unwrap_or_else(|error| panic!("client B got no JSON reply ({error}): {reply:?}"));
    assert_eq!(response["ok"], serde_json::Value::Bool(true), "client B: {response}");

    // A remains connected throughout B's reply and this bounded no-byte wait.
    // Release its observer before asserting, so a failed assertion also closes A.
    let observation = observed_a_rx.recv_timeout(Duration::from_millis(150));
    let _ = release_a.send(());
    let stalled = returned_a_rx.recv_timeout(Duration::from_millis(500))
        .expect("client A observer must return its stream");
    drop(stalled);
    assert!(
        matches!(observation, Err(RecvTimeoutError::Timeout) | Ok(Ok(0))),
        "client A must receive no bytes, got {observation:?}"
    );
    host.stop();
}
