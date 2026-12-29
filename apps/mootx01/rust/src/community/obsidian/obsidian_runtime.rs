//! `ObsidianRuntime`: the coordinator's state behind its one lock.
//!
//! No test file of its own: plain data with no behaviour; the coordinator's
//! tests in tests/integration/community_obsidian/ check how it changes.

use super::runtime_phase::RuntimePhase;

/// The phase, and how many times the service has started. A health-check
/// thread belongs to one start, and ends once `starts` has moved on or the
/// phase is no longer running.
#[derive(Debug)]
pub struct ObsidianRuntime {
    pub phase: RuntimePhase,
    pub starts: u64,
}
