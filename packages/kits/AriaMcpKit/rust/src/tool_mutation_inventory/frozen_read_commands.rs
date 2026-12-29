//! `frozen_read_commands`: the read commands of a command-classified tool.

use super::FROZEN_READ_COMMANDS;

/// The read commands of a command-classified tool, or `None` when `tool` is
/// classified by name.
pub fn frozen_read_commands(tool: &str) -> Option<&'static [&'static str]> {
    FROZEN_READ_COMMANDS
        .iter()
        .find(|(name, _)| *name == tool)
        .map(|(_, commands)| *commands)
}
