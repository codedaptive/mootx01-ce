use std::time::Instant;

use super::canary_token::canary_token;
#[cfg(not(unix))]
use super::no_unified_log::no_unified_log;

#[cfg(unix)]
use super::parse_log_output::parse_log_output;

#[cfg(unix)]
extern "C" {
    fn syslog(priority: std::os::raw::c_int, format: *const std::os::raw::c_char, ...);
}

#[cfg(unix)]
const LOG_NOTICE: std::os::raw::c_int = 5;

#[cfg(unix)]
pub(super) fn read_with_canary(started: Instant) -> Result<Vec<String>, String> {
    let token = canary_token();
    let line = std::ffi::CString::new(token.clone()).map_err(|e| e.to_string())?;
    // SAFETY: a constant "%s" format with one NUL-terminated string argument.
    unsafe { syslog(LOG_NOTICE, c"%s".as_ptr(), line.as_ptr()) };
    let seconds = started.elapsed().as_secs() + 2;
    let predicate = format!("processID == {} AND (subsystem == \"com.apple.coreml\" OR eventMessage CONTAINS \"{token}\")",
        std::process::id());
    let mut cmd = std::process::Command::new("/usr/bin/log");
    cmd.args(["show", "--style", "compact", "--info", "--last", &format!("{seconds}s"), "--predicate", &predicate]);
    let output = cmd.stderr(std::process::Stdio::null()).output().map_err(|e| format!("/usr/bin/log: {e}"))?;
    if !output.status.success() {
        return Err(format!("/usr/bin/log exited {}", output.status));
    }
    parse_log_output(&output.stdout, &token)
}

#[cfg(not(unix))]
pub(super) fn read_with_canary(_started: Instant) -> Result<Vec<String>, String> {
    no_unified_log(&canary_token())
}
