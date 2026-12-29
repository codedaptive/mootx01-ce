//! The Neural Engine rule for the ONNX encoders: a compile the engine refused
//! is never cached or used.
//!
//! `syslog(3)` and `/usr/bin/log` are unix; the declaration and the read are
//! compiled only there (a Windows link has no `syslog` symbol). On every other
//! platform there is no unified log to read: the canary goes to stderr, where
//! no reader looks, and the read returns an error at once, so `process_log`
//! is `Err` and `refusal_since` reports a refusal ("the process log could not
//! be read"), never a clean compile. Only a Core ML engine session is checked,
//! and Core ML is macOS-only, so no product path reaches that answer there.

mod canary_token;
mod coreml_fallback_marker;
mod log_reader;
mod logging_switched_off;
#[cfg(any(not(unix), test))]
mod no_unified_log;
mod parse_log_output;
mod process_log;
mod read_with_canary;
mod refusal_in;
mod refusal_since;
#[cfg(any(test, feature = "test-seams"))]
mod with_log_reader;

pub use coreml_fallback_marker::COREML_FALLBACK_MARKER;
pub use log_reader::LogReader;
pub use refusal_in::refusal_in;
pub use refusal_since::refusal_since;
#[cfg(any(test, feature = "test-seams"))]
pub use with_log_reader::with_log_reader;
#[cfg(all(unix, feature = "test-seams"))]
use logging_switched_off::logging_switched_off;
#[cfg(all(unix, feature = "test-seams"))]
use read_with_canary::read_with_canary;

/// Test-only access to the live log read for the validation program
/// `engine_refusal_live` (ruling S-502); built only with `test-seams`.
#[cfg(all(unix, feature = "test-seams"))]
pub mod test_seams;

#[cfg(test)]
mod tests;
