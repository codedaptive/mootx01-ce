//! `LogReader`, and the thread's scripted log a test binds.

use std::cell::RefCell;
use std::time::Instant;

/// Reads this process's `com.apple.coreml` log lines written since `started`.
pub type LogReader = dyn Fn(Instant) -> Result<Vec<String>, String>;

thread_local! {
    /// A scripted log a test binds for its own thread (`with_log_reader`);
    /// always empty outside the tests.
    pub(super) static SCRIPTED: RefCell<Option<Box<LogReader>>> = const { RefCell::new(None) };
}
