//! commands/dream.rs — `mootx01 dream`, the one-shot dreaming COORDINATOR
//! (GENIUSLOCUSKIT_SPEC § DUTY_LIFECYCLE). Launched by an operator, a script,
//! or the `drain` finisher; a stdio `serve` spawns nothing.
//!
//! Lifecycle:
//!   - `libc::setsid()` on Unix so a process-group kill aimed at a script does
//!     not reach it mid-batch.
//!   - Acquires the per-stream `"dreaming"` DrainLease (beside `queue.sqlite`,
//!     independent of the encode lease) and HEARTBEATS it for the whole run: a
//!     pass that pays a model-bound batch outlives DRAIN_LEASE_TTL_SECS, and a
//!     stale lease would let a second dreamer start on the same estate. If
//!     another dreamer holds a fresh lease it exits immediately.
//!   - Reads the command clock once and mints one session id (R-149), then
//!     calls `run_dreaming_cycle`, which hands (estate, owner, opening, now,
//!     session id, the manifest refresh) to
//!     `aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open`: after
//!     the open, the estate-manifest refresh (a failure ends the run, exit 1);
//!     then every due REM cycle (ALPHA if the queue holds jobs, THETA, BETA and
//!     OMEGA on their cadences), then one fact-extraction batch, then one
//!     lattice-score batch, then one batch of each duty in the duty pass
//!     (subject backfill, chest re-bin, anomaly sweep, wing lexicon, room
//!     topics, span encode last). Never loops until settled;
//!     `mootx01 drain` is the settle loop.
//!   - Stops the heartbeat, releases the lease, exits.

mod alpha_cycle_log_line;
mod mint_dream_session_id;
mod refresh_manifest_after_open;
mod run;

// `run` names these two sibling modules as `super::…`; importing them here keeps those paths resolving.
use super::{dream_error_line, dream_exit_code};

pub(crate) use alpha_cycle_log_line::alpha_cycle_log_line;
pub use run::run;

#[cfg(test)]
mod tests;
