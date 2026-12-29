//! Drift: the "what's changed about you" recipe (Lens 5, Surprise).
//! Recall a set, split it by event time into a before-window and an
//! after-window, build each window's distribution over rooms, and measure how
//! far the after-window has drifted (Jensen-Shannon / KL via NeuronKit `drift`).
//!
//! Split is on `event_time` (the memory's event clock), not `filed_at`
//! (the ingest clock). For back-dated bulk ingest the two differ. Splitting on
//! `filed_at` would put the whole back-dated corpus in the after-window.
//! `event_time` is non-optional on a Drawer. When the caller gives none, it
//! defaults to the capture time.
//!
//! Read-only.

mod drift_output;
mod run_drift;

pub use drift_output::DriftOutput;
pub use run_drift::run_drift;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
