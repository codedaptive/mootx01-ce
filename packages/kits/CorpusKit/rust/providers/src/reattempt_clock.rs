//! The clock an ONNX graph set's engine re-attempts are stamped on.
//!
//! The stamps are `Duration`s since a process-wide origin, not `Instant`s,
//! so the re-attempt decision takes its clock as an argument and its tests
//! pass fixed values: a clock read is not pure (S-650).

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The time since this process's re-attempt origin, set on the first call;
/// monotonic. Public for the `deadline_test_seams` facade; the module itself
/// is crate-private.
pub fn now() -> Duration {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed()
}
