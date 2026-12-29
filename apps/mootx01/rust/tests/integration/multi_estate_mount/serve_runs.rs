//! Running a `serve` child under a hard time limit, and watching one that starts.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::commands::{command, read_text};
use super::scratch_tree::Scratch;

/// How long a `serve` child may run before the test kills it.
pub(super) const SERVE_LIMIT: Duration = Duration::from_secs(60);

/// What a `serve` child left behind. `status` is None when the child was still
/// running at `SERVE_LIMIT` and was killed.
pub(super) struct Bounded {
    pub(super) status: Option<ExitStatus>,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

/// Run `mootx01 <args>` as a serve that should refuse, with a hard time limit.
/// Output goes to files in the scratch tree, so a grandchild that inherits them
/// cannot keep the test waiting after the child is killed.
pub(super) fn run_bounded(scratch: &Scratch, args: &[&str], env: &[(&str, &str)]) -> Bounded {
    let stdout_path = scratch.root.join("serve-stdout.txt");
    let stderr_path = scratch.root.join("serve-stderr.txt");
    let mut child = command(scratch, args, env)
        .stdout(Stdio::from(File::create(&stdout_path).expect("create serve stdout file")))
        .stderr(Stdio::from(File::create(&stderr_path).expect("create serve stderr file")))
        .spawn()
        .expect("spawn mootx01");
    let deadline = Instant::now() + SERVE_LIMIT;
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll mootx01") {
            break Some(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    Bounded {
        status,
        stdout: read_text(&stdout_path),
        stderr: read_text(&stderr_path),
    }
}

/// Start a serve that is expected to keep running, and watch its stderr until
/// `wanted` appears as a whole line. The child is killed either way. Returns
/// whether the line appeared and the stderr seen. The resident-start lock is held
/// throughout, so this serve starts alone.
pub(super) fn serve_until_line(scratch: &Scratch, args: &[&str], wanted: &str) -> (bool, String) {
    let _resident = crate::scratch::resident_start();
    let mut child = command(scratch, args, &[])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mootx01");
    let deadline = Instant::now() + SERVE_LIMIT;
    let mut reader = BufReader::new(child.stderr.take().expect("piped serve stderr"));
    let (sender, receiver) = std::sync::mpsc::channel();
    // Never join this reader: a grandchild can hold the pipe open after the
    // child is killed. run_bounded uses files for the same inheritance reason.
    std::thread::spawn(move || loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || sender.send(line).is_err() {
            break;
        }
    });
    let mut stderr = String::new();
    let found = loop {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            break false;
        };
        match receiver.recv_timeout(remaining) {
            Ok(line) => {
                let matched = line.lines().any(|line| line == wanted);
                stderr.push_str(&line);
                if matched {
                    break true;
                }
            }
            // A disconnected channel is EOF; a timeout is the overall serve limit.
            Err(_) => break false,
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    for line in receiver.try_iter() {
        stderr.push_str(&line);
    }
    (found, stderr)
}

/// Start a serve that is expected to keep running, with `env` set, and watch until
/// `wanted` exists on disk. The child is killed either way. Returns whether the file
/// appeared while the serve was still running, and the serve's stderr seen. The
/// resident-start lock is held throughout, so this serve starts alone.
pub(super) fn serve_until_file(scratch: &Scratch, args: &[&str], env: &[(&str, &str)], wanted: &Path) -> (bool, String) {
    let _resident = crate::scratch::resident_start();
    let stderr_path = scratch.root.join("serve-file-stderr.txt");
    let mut child = command(scratch, args, env)
        .stdout(Stdio::null())
        .stderr(Stdio::from(File::create(&stderr_path).expect("create serve stderr file")))
        .spawn()
        .expect("spawn mootx01");
    let deadline = Instant::now() + SERVE_LIMIT;
    let found = loop {
        if wanted.exists() {
            break true;
        }
        if Instant::now() >= deadline || matches!(child.try_wait(), Ok(Some(_))) {
            break false;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = child.kill();
    let _ = child.wait();
    (found, read_text(&stderr_path))
}

/// A loopback port that was free a moment ago. The listener is dropped at once.
pub(super) fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind a loopback port")
        .local_addr()
        .expect("read the bound address")
        .port()
}
