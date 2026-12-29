//! Test support for the Federation backend, compiled only with the
//! `test-support` feature. Not production API.
//!
//! `wait_for_observer_drain` lets a test prove that nothing was queued: it
//! waits until every observer worker of an enabled engine has handled the
//! writes that returned before the wait, so an empty `_fed_outbox` afterwards
//! means those writes were not captured, not that they were still in flight.
//!
//! `seed_hlc_generator` (re-exported from its own file) replaces an engine's
//! HLC generator state, for example with an exhausted one.
//!
//! The other items live in their own child files and are re-exported here.

mod default_observer_drain_timeout;
mod federation_drain_marker;
mod federation_observer_drain_error;
mod wait_for_observer_drain;

pub use super::seed_hlc_generator::seed_hlc_generator;
pub use default_observer_drain_timeout::DEFAULT_OBSERVER_DRAIN_TIMEOUT;
pub use federation_drain_marker::FederationDrainMarker;
pub use federation_observer_drain_error::FederationObserverDrainError;
pub use wait_for_observer_drain::wait_for_observer_drain;
