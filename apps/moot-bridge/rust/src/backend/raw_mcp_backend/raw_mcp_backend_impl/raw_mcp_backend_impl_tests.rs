// codechi:test zit
use super::*;
use std::time::{Duration, Instant};

/// A generous hang bound, mirroring `tests/child_wait.rs`'s `CHILD_EXIT_BOUND`,
/// which this library test cannot import. A correct run should not reach it,
/// even under heavy load.
const NO_READER_BOUND: Duration = Duration::from_secs(60);

/// A refused write to a live backend with closed stdin is a `BackendError`
/// naming the broken pipe. The stub stays alive beyond the probe window;
/// probes are bounded by elapsed time and accepted bytes.
#[test]
fn write_to_a_backend_with_no_reader_is_typed() {
    let directory = std::env::temp_dir().join(format!("bridge closed {}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let script = directory.join("closed-backend.sh");
    std::fs::write(&script, "#!/bin/sh\nexec 0<&-\nprintf 'closed\\n'\nexec sleep 120\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let command = format!("\"{}\"", script.to_str().unwrap());
    let mut backend = RawMcpBackend::start("closed", &command).unwrap();
    assert_eq!(backend.read_line().unwrap(), "closed");
    // An empty message: send_notification appends one newline, so each probe writes one byte.
    const PROBE: &str = "";
    let probe_bytes = PROBE.len() + 1;
    // The accepted bytes stay under 512, PIPE_BUF on macOS and below the one-page Linux
    // minimum, so the pipe can always hold them and no probe write can block, even if
    // another process holds the read end open without reading. At one byte every 100 ms
    // the budget is spent after about 48 s, before NO_READER_BOUND, and that ends a wait
    // that never sees a refusal.
    let mut accepted_bytes = 0;
    let deadline = Instant::now() + NO_READER_BOUND;
    let error = loop {
        if accepted_bytes + probe_bytes > 480 {
            panic!("no write was refused before the probe budget, kept below PIPE_BUF so no write can block, was spent");
        }
        if let Err(error) = backend.send_notification(PROBE) {
            break error;
        }
        accepted_bytes += probe_bytes;
        if Instant::now() >= deadline {
            panic!("no write to the closed backend was refused within {NO_READER_BOUND:?}");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(matches!(&error, BackendError::Message(message) if message.contains("Broken pipe")), "{error}");
    assert!(backend.send_and_receive(r#"{"jsonrpc":"2.0","id":1,"method":"x"}"#).is_err());
    drop(backend);
    let _ = std::fs::remove_dir_all(&directory);
}
