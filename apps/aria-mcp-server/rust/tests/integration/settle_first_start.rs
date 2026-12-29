//! The OS checks a newly linked binary on its first run. This one-time cost
//! grows with system load and with concurrent first runs.

use crate::aria_mcp_command::aria_mcp_command;
use crate::support::{Mootx01Env, Scratch};
use std::process::Stdio;
use std::sync::Once;
use std::time::{Duration, Instant};

/// Run `aria-mcp --help` once so `run_aria_mcp`'s ten-second limit checks
/// the binary, not the OS. The 120-second limit checks for a hang on that
/// first start separately. The tests check exit statuses.
pub(crate) fn settle_first_start() {
    static FIRST_START: Once = Once::new();
    FIRST_START.call_once(|| {
        let scratch = Scratch::new();
        let mut child = aria_mcp_command(&scratch, &["--help"], Mootx01Env::Cleared, &[])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn aria-mcp for first start");
        let deadline = Instant::now() + Duration::from_secs(120);
        while child.try_wait().expect("poll aria-mcp first start").is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("aria-mcp first start exceeded 120 seconds");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });
}
