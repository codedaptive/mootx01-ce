//! commands/agents_held_by_upgrade/set_agents_held_by_upgrade.rs — the writer of the process-wide
//! upgrade-hold flag.

use std::sync::atomic::Ordering;

/// Record, process-wide, whether an upgrade hold has the daemon stopped, so
/// the resident check says so instead of why it did not stop the daemon.
pub fn set_agents_held_by_upgrade(held: bool) {
    super::AGENTS_HELD_BY_UPGRADE.store(held, Ordering::SeqCst);
}
