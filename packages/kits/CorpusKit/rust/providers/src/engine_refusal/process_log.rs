use std::time::Instant;

use super::logging_switched_off::logging_switched_off;
use super::read_with_canary::read_with_canary;

/// This process's `com.apple.coreml` log over the seconds since `started`
/// (plus two, so a line stamped as the compile began is never missed), read
/// only once the canary written just before it comes back.
pub(super) fn process_log(started: Instant) -> Result<Vec<String>, String> {
    if logging_switched_off(std::env::var("OS_ACTIVITY_MODE").ok().as_deref()) {
        return Err("OS_ACTIVITY_MODE switches the process log off".into());
    }
    read_with_canary(started)
}
