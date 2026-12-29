// CrossEncoderTimings: the timing values the lifecycle runs under, and the retry schedule.

use super::{CROSS_ENCODER_IDLE_UNLOAD_MILLIS, CROSS_ENCODER_RETRY_CAP_MILLIS, CROSS_ENCODER_RETRY_START_MILLIS};

/// The values the lifecycle runs under. `Default` is the three constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrossEncoderTimings {
    /// Idle time after which a loaded scorer is released, milliseconds.
    pub idle_unload_millis: i64,
    /// Wait after the first failed load, milliseconds.
    pub retry_start_millis: i64,
    /// Ceiling of the doubling retry wait, milliseconds.
    pub retry_cap_millis: i64,
}

impl Default for CrossEncoderTimings {
    fn default() -> Self {
        Self {
            idle_unload_millis: CROSS_ENCODER_IDLE_UNLOAD_MILLIS,
            retry_start_millis: CROSS_ENCODER_RETRY_START_MILLIS,
            retry_cap_millis: CROSS_ENCODER_RETRY_CAP_MILLIS,
        }
    }
}

impl CrossEncoderTimings {
    /// The wait after the `consecutive_failures`-th failed load in a row
    /// (1-based): the start value doubled per earlier failure, capped.
    pub fn retry_wait_millis(&self, consecutive_failures: u32) -> i64 {
        let mut wait = self.retry_start_millis;
        for _ in 1..consecutive_failures {
            wait = wait.saturating_mul(2);
            if wait >= self.retry_cap_millis {
                return self.retry_cap_millis;
            }
        }
        wait.min(self.retry_cap_millis)
    }
}
