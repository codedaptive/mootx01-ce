//! Build serial derivation for `moot_estate_ping`.
//!
//! Provides a single entry point — `derive()` — that returns a build
//! serial string computed once at server startup and stored on the
//! dispatcher so `moot_estate_ping` can report it without any per-call
//! filesystem access.
//!
//! ## Override
//!
//! If `MOOTX01_BUILD_SERIAL` is set and non-empty, it is returned verbatim.
//! This lets test harnesses and CI inject a known serial without recompiling.
//!
//! ## Derived value
//!
//! When the env override is absent, the serial is derived from the running
//! executable's modification time and byte count:
//!
//!   `<mtime-yyyyMMddHHmmss>/<8-hex-fingerprint>`
//!
//! The 8-hex fingerprint is the lower 32 bits of
//! `mtime_seconds XOR file_size`, formatted as zero-padded lowercase hex.
//! This is not a cryptographic hash — its sole purpose is build identity:
//! the value changes on every relink because the linker always updates
//! the mtime and the output size varies with code changes. Only filesystem
//! metadata is queried (one `std::fs::metadata` call, no file read).
//!
//! On any error (exe path unavailable, metadata unreadable), falls back
//! to `"unknown"` so the server still starts cleanly.
//!
//! The serial is a per-binary self-report: it differs across binaries, OS and
//! mtime by design, so it is not a conformance value.

mod derive;

pub use derive::derive;

/// Exact-test isolation for lib tests whose readers cannot share a test lock,
/// and the child runner behind `runtime::mootai_install_test_support` and the judge
/// route test. The dev-only `test-seams` feature also compiles it on unix for
/// rust/tests/integration. Dev-only, not product API.
#[cfg(any(test, all(unix, feature = "test-seams")))]
pub mod test_process;
