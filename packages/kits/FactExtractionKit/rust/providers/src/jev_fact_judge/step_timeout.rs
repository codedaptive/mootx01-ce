use super::{JevJudgeFailure, JEV_TIMEOUT};
use std::time::Duration;

/// The time left before `deadline`, at most `JEV_TIMEOUT`; `Timeout` once it passed.
pub(super) fn step_timeout(deadline: std::time::Instant) -> Result<Duration, JevJudgeFailure> {
    let left = deadline.saturating_duration_since(std::time::Instant::now());
    if left.is_zero() { return Err(JevJudgeFailure::Timeout); }
    Ok(left.min(JEV_TIMEOUT))
}
