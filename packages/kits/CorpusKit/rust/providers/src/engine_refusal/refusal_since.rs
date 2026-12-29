//! `refusal_since`.

use std::time::Instant;

use super::log_reader::SCRIPTED;
use super::process_log::process_log;
use super::refusal_in;

/// The refusal a compile started at `started` met, if any: the marking log
/// line, or why the log could not be read (a refusal too).
pub fn refusal_since(started: Instant) -> Option<String> {
    let lines = SCRIPTED.with(|slot| slot.borrow().as_ref().map(|reader| reader(started)));
    match lines.unwrap_or_else(|| process_log(started)) {
        Ok(lines) => refusal_in(&lines),
        Err(error) => Some(format!("the process log could not be read: {error}")),
    }
}
