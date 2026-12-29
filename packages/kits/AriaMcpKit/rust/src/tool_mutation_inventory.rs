//! tool_mutation_inventory.rs — how every reachable tool behaves under the
//! frozen posture, and which tools change an estate.
//!
//! The frozen dispatcher reads two tables the installer does not:
//! `FROZEN_READ_COMMANDS` (tools whose frozen decision is made per
//! call from their `command` argument), and `FROZEN_READ_TOOLS` (the explicit
//! allow-list of pure reads). Every reachable tool name is in exactly one of
//! the read set, the refused set, or the command-classified set; the tests in
//! `tool_mutation_inventory/tool_mutation_inventory_tests.rs` hold that
//! invariant against the live tool list under every opt-in flag, so a new tool
//! cannot reach a frozen serve unclassified.
//!
//! One item per file under `tool_mutation_inventory/`; this file declares them
//! and re-exports each at its `crate::tool_mutation_inventory::` path.

mod additive_write_tools;
mod destructive_tools;
mod frozen_read_commands;
mod frozen_read_commands_table;
mod frozen_read_tools;
mod is_frozen_refused;
mod mutation_tools;
#[cfg(test)]
mod tool_mutation_inventory_tests;

pub use additive_write_tools::ADDITIVE_WRITE_TOOLS;
pub use destructive_tools::DESTRUCTIVE_TOOLS;
pub use frozen_read_commands::frozen_read_commands;
pub use frozen_read_commands_table::FROZEN_READ_COMMANDS;
pub use frozen_read_tools::FROZEN_READ_TOOLS;
pub use is_frozen_refused::is_frozen_refused;
pub use mutation_tools::MUTATION_TOOLS;
