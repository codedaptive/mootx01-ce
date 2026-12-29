//! commands/agents_held_by_upgrade.rs — the process-wide flag that says an
//! upgrade hold has the resident daemon stopped.

use std::sync::atomic::{AtomicBool, Ordering};

mod set_agents_held_by_upgrade;

pub use set_agents_held_by_upgrade::set_agents_held_by_upgrade;

/// Whether this process's upgrade runs under a parent's (or its own) hold.
static AGENTS_HELD_BY_UPGRADE: AtomicBool = AtomicBool::new(false);

/// Whether an upgrade hold has the daemon stopped (`set_agents_held_by_upgrade`).
pub fn agents_held_by_upgrade() -> bool {
    AGENTS_HELD_BY_UPGRADE.load(Ordering::SeqCst)
}

#[cfg(test)]
#[path = "agents_held_by_upgrade_tests.rs"]
mod tests;
