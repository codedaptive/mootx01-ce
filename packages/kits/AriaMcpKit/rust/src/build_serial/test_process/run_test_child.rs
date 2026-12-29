//! `run_test_child`: run a test child to exit and capture its output.

use std::process::{Command, Stdio};
use std::time::Duration;

use super::HANG_BACKSTOP;

/// Run `command` as a test child, wait for its exit and capture its output.
/// Exit is polled independently of EOF because descendants may inherit the
/// pipes. `HANG_BACKSTOP` bounds the exit wait; detached readers have an
/// output deadline, and incomplete output is a failure.
pub fn run_test_child(command: &mut Command) -> String {
    use std::io::Read;
    use std::time::Instant;
    let timeout = HANG_BACKSTOP;

    fn capture(mut pipe: impl Read + Send + 'static) -> std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>> {
        let (tx, rx) = std::sync::mpsc::channel();
        // A descendant may hold this pipe after the test child exits. Never
        // join this reader; its receiver has an independent deadline below.
        let _ = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = pipe.read_to_end(&mut bytes).map(|_| bytes);
            let _ = tx.send(result);
        });
        rx
    }

    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let deadline = Instant::now() + timeout;
    let stdout = capture(child.stdout.take().unwrap());
    let stderr = capture(child.stderr.take().unwrap());
    let status = loop {
        if let Some(status) = child.try_wait().expect("read test child exit status") {
            break Some(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            child.wait().expect("reap timed-out test child");
            break None;
        }
        // std::process has no timed exit notification. Poll only the real
        // process status, never a pipe's EOF as a proxy for termination.
        std::thread::sleep(Duration::from_millis(5));
    };

    // Bound output collection at the exit deadline plus a short grace;
    // an early exit can leave most of that budget for inherited pipes.
    let output_deadline = deadline + Duration::from_millis(250);
    let mut output = String::new();
    let mut incomplete = Vec::new();
    for (name, reader) in [("stdout", stdout), ("stderr", stderr)] {
        match reader.recv_timeout(output_deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(bytes)) => {
                output.push_str(&String::from_utf8_lossy(&bytes));
                output.push('\n');
            }
            Ok(Err(error)) => incomplete.push(format!("{name} read failed: {error}")),
            Err(error) => incomplete.push(format!("{name} output incomplete: {error}")),
        }
    }
    output.push_str(&incomplete.join("\n"));
    assert!(status.is_some_and(|status| status.success()),
        "test child failed or exceeded {timeout:?} ({status:?}):\n{output}");
    assert!(incomplete.is_empty(), "test child output incomplete:\n{output}");
    assert!(output.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;")),
        "test child must execute exactly one test:\n{output}");
    output
}
