//! Waits for a minisign child within its bound, shared by verification and the tests.

use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

use super::minisign_constants::MINISIGN_REAP_GRACE;
use super::release_error::ReleaseError;

/// Wait for either minisign child, killing it on timeout or a wait error and
/// limiting subsequent reap attempts to `MINISIGN_REAP_GRACE`.
pub(super) fn wait_for_minisign(
    mut child: Child,
    timeout: Duration,
    phase: &str,
) -> Result<ExitStatus, ReleaseError> {
    let started = Instant::now();
    let error = loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(error) => break ReleaseError::Io(error),
        }
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            break ReleaseError::Checksum(format!(
                "minisign {phase} timed out after {} ms and was killed; release signature not verified",
                timeout.as_millis()
            ));
        }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    };

    let _ = child.kill();
    let reap_started = Instant::now();
    loop {
        if matches!(child.try_wait(), Ok(Some(_))) {
            break;
        }
        let remaining = MINISIGN_REAP_GRACE.saturating_sub(reap_started.elapsed());
        if remaining.is_zero() {
            break;
        }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
    Err(error)
}
