// codechi:test zut
//! Deadline-bound child cleanup and output collection shared by executable tests.

use std::io::{self, Read};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// A generous hang bound for executable shutdown, probes, and captured pipe EOF.
/// It is intended not to be reached by a correct run, even under heavy load;
/// these tests have no outer time limit.
pub(crate) const CHILD_EXIT_BOUND: Duration = Duration::from_secs(60);

/// A child with stderr drained from launch and stdout collected during `wait`.
pub(crate) struct ChildWait {
    child: Child,
    command: String,
    stderr: Receiver<io::Result<Vec<u8>>>,
}

impl ChildWait {
    /// Spawns `command` with both output pipes, immediately draining stderr off-thread.
    pub(crate) fn spawn(command: &mut Command) -> io::Result<Self> {
        let description = format!("{command:?}");
        let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let stderr = drain_pipe(child.stderr.take().expect("stderr is piped"));
        Ok(Self { child, command: description, stderr })
    }

    /// Bounds process exit and pipe collection by one deadline, killing and reaping on timeout.
    /// Pipe EOF is bounded even after the child exits: a grandchild may still own a writer.
    pub(crate) fn wait(&mut self, bound: Duration) -> Result<Output, String> {
        let deadline = Instant::now() + bound;
        let stdout = drain_pipe(self.child.stdout.take().expect("stdout is piped"));
        drop(self.child.stdin.take());
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {}
                Err(error) => return Err(format!("poll {}: {error}", self.command)),
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                let cleanup = self.kill_and_reap();
                let detail = cleanup.err().map(|error| format!("; cleanup failed: {error}")).unwrap_or_default();
                return Err(format!("command {} timed out after {bound:?} waiting for exit{detail}", self.command));
            }
            // Poll at most every 10 ms, shortening the final interval to the remaining time.
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        };
        let stdout = self.collect_pipe(&stdout, "stdout", deadline, bound)?;
        let stderr = self.collect_pipe(&self.stderr, "stderr", deadline, bound)?;
        Ok(Output { status, stdout, stderr })
    }

    /// Waits only for the time left on the process deadline, never joining a pipe reader.
    fn collect_pipe(
        &self,
        pipe: &Receiver<io::Result<Vec<u8>>>,
        name: &str,
        deadline: Instant,
        bound: Duration,
    ) -> Result<Vec<u8>, String> {
        match pipe.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(bytes)) => Ok(bytes),
            Ok(Err(error)) => Err(format!("read {name} for {}: {error}", self.command)),
            Err(RecvTimeoutError::Timeout) => Err(format!(
                "command {} timed out after {bound:?} collecting {name} (child exited; pipe still open)",
                self.command
            )),
            Err(RecvTimeoutError::Disconnected) => Err(format!("{name} reader for {} disconnected", self.command)),
        }
    }

    /// Reaps a live child after SIGKILL, without waiting for its inherited pipes to close.
    fn kill_and_reap(&mut self) -> io::Result<()> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
            // SIGKILL has already been sent; this wait only reaps that child, not pipe EOF.
            self.child.wait()?;
        }
        Ok(())
    }
}

impl Drop for ChildWait {
    /// Stops the child even when a reply assertion panics before the explicit wait.
    fn drop(&mut self) {
        let _ = self.kill_and_reap();
    }
}

/// Drains a pipe on a detached reader and reports completion through a bounded-wait channel.
/// Readers are never joined: a surviving grandchild may keep an inherited pipe open.
fn drain_pipe<R: Read + Send + 'static>(mut pipe: R) -> Receiver<io::Result<Vec<u8>>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = pipe.read_to_end(&mut bytes).map(|_| bytes);
        let _ = tx.send(result);
    });
    rx
}

/// A non-exiting child must produce a named timeout, be killed and reaped, and return promptly.
#[test]
fn never_exiting_child_is_killed_and_reaped_at_deadline() {
    let mut child = ChildWait::spawn(Command::new("/bin/sleep").arg("60")).expect("spawn sleep");
    let bound = Duration::from_millis(500);
    let start = std::time::Instant::now();
    let error = child.wait(bound).expect_err("sleep must exceed the deadline");
    let elapsed = start.elapsed();
    eprintln!("never_exiting_child_is_killed_and_reaped_at_deadline: {elapsed:?}");
    assert!(error.contains("timed out") && error.contains("/bin/sleep") && error.contains("500ms"), "{error}");
    let status = child.child.try_wait().expect("query reaped child").expect("child is no longer running");
    assert!(!status.success(), "the sleeping child was killed, not allowed to finish");
    assert!(elapsed >= bound && elapsed < Duration::from_secs(30), "{elapsed:?}");
}

/// An exited child cannot make output collection hang while its grandchild holds stdout open.
#[test]
fn inherited_stdout_is_bounded_after_child_exit() {
    let dir = crate::scratch::ScratchDir::new(&format!("moot bridge pipe-holder {}", std::process::id()));
    let pid_file = dir.root.join("grandchild.pid");
    // Keep cleanup alive across every assertion, including a pipe-timeout assertion failure.
    let _cleanup = GrandchildCleanup { pid_file: pid_file.clone() };
    let mut child = ChildWait::spawn(
        Command::new("/bin/sh")
            .arg("-c")
            .arg("sleep 60 & echo $! > \"$1\"; exit 0")
            .arg("pipe-holder")
            .arg(&pid_file),
    ).expect("spawn parent of pipe holder");
    let bound = Duration::from_millis(500);
    let start = Instant::now();
    let error = child.wait(bound).expect_err("grandchild keeps stdout open beyond the deadline");
    let elapsed = start.elapsed();
    eprintln!("inherited_stdout_is_bounded_after_child_exit: {elapsed:?}");
    assert!(error.contains("/bin/sh") && error.contains("500ms") && error.contains("collecting stdout"), "{error}");
    assert!(child.child.try_wait().expect("query exited parent").expect("parent exited").success());
    assert!(elapsed >= bound && elapsed < Duration::from_secs(30), "{elapsed:?}");
}

/// A pipe-holding grandchild is stopped even when its parent's test fails.
struct GrandchildCleanup {
    pid_file: std::path::PathBuf,
}

impl Drop for GrandchildCleanup {
    /// Kills the shell fixture's recorded child; `/bin/kill` itself exits immediately.
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(&self.pid_file) {
            let _ = Command::new("/bin/kill").args(["-KILL", pid.trim()]).status();
        }
    }
}

/// Both readers must drain concurrently when stderr is larger than a pipe's buffer.
#[test]
fn captures_stdout_and_large_stderr() {
    let mut child = ChildWait::spawn(
        Command::new("/bin/sh").args(["-c", "head -c 262144 /dev/zero >&2; printf ready"]),
    ).expect("spawn output fixture");
    let output = child.wait(CHILD_EXIT_BOUND).expect("both pipes must be drained");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"ready");
    assert_eq!(output.stderr, vec![0; 262144]);
}
