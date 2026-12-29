//! Run the mootx01 binary with a bounded execution time.

use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

pub(super) fn run_bounded(root: &Path, args: &[&str], frozen_env: bool) -> (ExitStatus, String, String) {
    let stdout = root.join("stdout");
    let stderr = root.join("stderr");
    let mut command = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    command.args(args)
        .env("HOME", root.join("home"))
        .env("XDG_DATA_HOME", root.join("data"))
        .stdin(Stdio::null())
        .stdout(Stdio::from(File::create(&stdout).unwrap()))
        .stderr(Stdio::from(File::create(&stderr).unwrap()));
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            command.env_remove(key);
        }
    }
    if frozen_env {
        command.env("MOOTX01_FROZEN", "1");
    }
    let mut child = command.spawn().expect("spawn mootx01");
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll mootx01") {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().expect("kill timed-out mootx01");
            child.wait().expect("reap timed-out mootx01");
            panic!("mootx01 {args:?} did not exit within 60 seconds");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    (status, fs::read_to_string(stdout).unwrap(), fs::read_to_string(stderr).unwrap())
}
