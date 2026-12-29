//! Capture stamps follow the caller's `now` (S-282), except for per-row capture
//! dates in batches. The estate is provisioned before the supplied `NOW`, so the
//! hybrid logical clock never clamps a stamp to a later provisioning time, and
//! each audit stamp read back is the supplied instant itself. The observer tests
//! require the caller's `now` in both `observe` and `finish`. Test names are the
//! Swift port's (`CaptureNowTests.swift`), so the twins pair by name (R-14).
//!
//! The telemetry twins hold `crate::serial::global_lock()` for their whole body,
//! because the Intellectus sink and enabled flag are process-wide.
//!
//! The tests live in `capture_now_tests/`, one file per capture path; the shared
//! instants, estate and frame builders and stamp assertions are in `support.rs`.

mod support;
mod capture;
mod capture_batch;
mod telemetry;
mod observer;
