//! IntellectusLib — substrate self-report telemetry faculty.
//!
//! Zero-dependency leaf library. Depends on `std` only. Consumers are
//! listed in AGENTS.md. It is the floor of the dependency tree, so it
//! creates no layering cycle.
//!
//! ## Public surface
//!
//! - [`StatSample`] — the telemetry datum: a `Metric`, or an estate `Event`
//! - [`EventKind`] — the verb class carried by an `Event` sample
//! - [`StatsSink`] — trait for receiving `StatSample` values
//! - [`NoOpSink`] — the default discard implementation
//! - [`RecentWindowSink`] — bounded ring-buffer sink exposing a recent window
//! - [`Intellectus`] — global holder: installed sink + atomic enabled flag
//! - [`report!`] — macro for short-circuit emission
//!
//! ## Design invariant
//!
//! When monitoring is disabled (the default), the `report!` macro
//! argument is **never evaluated**. Off-path cost: one atomic load +
//! branch. No allocation, no payload construction.
//!
//! ## Example
//!
//! ```rust
//! use intellectus_lib::{Intellectus, StatSample, report};
//!
//! // Monitoring stays off here, so the default NoOpSink is in place.
//! Intellectus::set_enabled(false);
//!
//! // The argument expression is NEVER evaluated when disabled.
//! report!(StatSample::metric(
//!     "locus.capture.latency_ms".into(),
//!     42.5,
//!     Default::default(),
//!     0.0,
//! ));
//! ```

// ─────────────────────────────────────────────────────────────────
// DO NOT IMPORT SUBSTRATE MATH.
//
// This crate is the dependency floor. It depends on std only.
// Do not add substrate-types, substrate-kernel, or any other
// repo crate. Higher crates that need both telemetry and substrate
// math depend on both independently; this crate's zero-dep status
// is what allows them to do so without cycles.
// ─────────────────────────────────────────────────────────────────


mod sample;
pub use sample::{StatSample, EventKind};

mod sink;
pub use sink::{StatsSink, NoOpSink};

mod window;
pub use window::RecentWindowSink;

mod holder;
pub use holder::IntellectusHolder;

mod global;
pub use global::Intellectus;

/// Short-circuit emission macro.
///
/// Expands to an `Intellectus::is_enabled()` check followed by
/// `Intellectus::report_sample` on the argument. The argument
/// expression is evaluated **only** when `Intellectus::is_enabled()`
/// returns `true`. When disabled, the macro expands to a single
/// `AtomicBool::load + branch` with no allocation.
///
/// # Example
///
/// ```rust
/// use intellectus_lib::{Intellectus, StatSample, report};
///
/// Intellectus::set_enabled(false);
///
/// let mut counter = 0usize;
/// report!({
///     counter += 1;   // NEVER runs when disabled
///     StatSample::metric("test".into(), 1.0, Default::default(), 0.0)
/// });
/// assert_eq!(counter, 0);
/// ```
#[macro_export]
macro_rules! report {
    ($make:expr) => {
        if $crate::Intellectus::is_enabled() {
            $crate::Intellectus::report_sample($make)
        }
    };
}
