//! Fresh-process isolation only where a named reader cannot coordinate shared state.
//!
//! Each isolated test names its state and reader at the test or in its module doc.
//! A child is not needed merely to give a test its own scratch files.

use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

/// The selected test name also prevents a child from recursively spawning itself.
const CHILD_TEST: &str = "ARIA_MCP_ISOLATED_TEST";
/// A broken-child bound, not a test's expected runtime or its own operation deadline.
const CHILD_TIMEOUT: Duration = Duration::from_secs(600);

/// Returns true after the parent has proved its exact test passed in a fresh child.
///
/// Call before touching process state, returning from the test when this returns true.
/// Libtest names its test thread with the complete module-qualified name, so no extra
/// child-entry tests are needed. Only that test runs in the child; its original body
/// runs when this returns false. Both the body marker and libtest's one-pass summary
/// are required, so a stale filter matching zero tests cannot silently succeed.
pub fn run_in_child() -> bool {
    run_in_child_within(CHILD_TIMEOUT)
}

/// Runs one isolated test with the supplied broken-child output deadline.
pub fn run_in_child_within(timeout: Duration) -> bool {
    let thread = std::thread::current();
    let name = thread.name().expect("libtest must name the test thread");
    let marker = format!("isolated test body: {name}");
    if let Ok(selected) = std::env::var(CHILD_TEST) {
        assert_eq!(selected, name, "the child must run only its selected test");
        eprintln!("{marker}");
        return false;
    }

    let child = Command::new(std::env::current_exe().expect("current test executable"))
        .args(["--exact", name, "--nocapture", "--include-ignored", "--test-threads=1"])
        .env(CHILD_TEST, name)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn isolated test");
    let (status, stdout, stderr) = wait_for_output(child, timeout);
    assert!(
        status.is_some_and(|status| status.success())
            && stdout.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed; 0 ignored;"))
            && stderr.lines().any(|line| line == marker),
        "isolated test {name} must run its body and pass exactly once; status {status:?}; stdout:\n{stdout}\nstderr:\n{stderr}"
    );
    true
}

/// Waits for process termination and pipe collection against one deadline.
/// A timed-out child is killed and reaped, with a short output-collection grace.
/// Missing output is marked incomplete and returns no status, so callers cannot
/// accept a successful exit without collecting the required proof output.
pub fn wait_for_output(mut child: Child, timeout: Duration) -> (Option<ExitStatus>, String, String) {
    let deadline = Instant::now() + timeout;
    let stdout = child.stdout.take().map(output_reader);
    let stderr = output_reader(child.stderr.take().expect("child stderr must be piped"));
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll isolated test") {
            break Some(status);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            child.kill().expect("kill timed-out isolated test");
            child.wait().expect("reap timed-out isolated test");
            break None;
        }
        // std has no portable process-exit event. Poll the actual process, not
        // pipe EOF: a live child may close stderr before its work has ended.
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    };
    // Give readers a scheduling turn to collect final bytes after a kill, but
    // never wait for descendants that keep an inherited pipe open indefinitely.
    let output_deadline = if status.is_none() {
        Instant::now() + Duration::from_millis(250)
    } else {
        deadline
    };
    let mut complete = true;
    let mut receive = |reader: Receiver<std::io::Result<String>>, stream: &str| {
        match reader.recv_timeout(output_deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(text)) => text,
            Ok(Err(error)) => {
                complete = false;
                format!("[incomplete {stream}: {error}]")
            }
            Err(error) => {
                complete = false;
                format!("[incomplete {stream}: {error}]")
            }
        }
    };
    let stdout = stdout.map(|reader| receive(reader, "stdout")).unwrap_or_default();
    let stderr = receive(stderr, "stderr");
    (status.filter(|_| complete), stdout, stderr)
}

/// Readers are detached: a descendant may inherit a pipe beyond the child deadline.
/// The parent bounds channel receives instead of joining a potentially blocked read.
fn output_reader(mut pipe: impl Read + Send + 'static) -> Receiver<std::io::Result<String>> {
    let (sender, reader) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let result = pipe.read_to_string(&mut text).map(|_| text);
        let _ = sender.send(result);
    });
    reader
}
