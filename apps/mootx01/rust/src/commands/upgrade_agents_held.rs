//! commands/upgrade_agents_held.rs — the marker `mootx01 upgrade` sets in its
//! re-executed convergence child's environment while it holds the daemon
//! down, and how the child reads it. The Swift port's
//! `UpgradeCommand+AgentsHold` gives the same marker.

mod agents_held_by_parent;
mod child_env_key;

pub use agents_held_by_parent::agents_held_by_parent;
pub use child_env_key::CHILD_ENV_KEY;

#[cfg(test)]
#[path = "upgrade_agents_held_tests.rs"]
mod tests;
