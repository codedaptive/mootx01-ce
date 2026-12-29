//! `transition_disable`: the disable transition, with `extract_checkpoint`,
//! the helper only it uses.

use super::ObsidianStatus;

/// Apply a disable transition, preserving checkpoint fields.
///
/// Any active state transitions to `paused`; checkpoint_at and record_count
/// are carried forward unchanged so that re-enable can resume without a
/// full rescan.
pub fn transition_disable(status: &ObsidianStatus) -> ObsidianStatus {
    // Extract checkpoint fields from whatever state we are in.
    let (checkpoint_at, record_count) = extract_checkpoint(status);
    ObsidianStatus::Paused { checkpoint_at, record_count }
}

/// Extract checkpoint fields from any ObsidianStatus variant.
///
/// Used by transition_disable to carry checkpoint forward into Paused.
fn extract_checkpoint(status: &ObsidianStatus) -> (Option<String>, Option<i64>) {
    match status {
        ObsidianStatus::Starting  | ObsidianStatus::Scanning => (None, None),
        ObsidianStatus::Synchronizing { checkpoint_at, record_count, .. }
        | ObsidianStatus::Idle      { checkpoint_at, record_count }
        | ObsidianStatus::Waiting   { checkpoint_at, record_count, .. }
        | ObsidianStatus::Paused    { checkpoint_at, record_count }
        | ObsidianStatus::Interrupted { checkpoint_at, record_count, .. }
        | ObsidianStatus::Blocked   { checkpoint_at, record_count, .. }
        | ObsidianStatus::Failed    { checkpoint_at, record_count, .. } => {
            (checkpoint_at.clone(), *record_count)
        }
    }
}

#[cfg(test)]
#[path = "transition_disable_tests.rs"]
mod tests;
