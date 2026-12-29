//! `FROZEN_READ_COMMANDS`: the command-classified tools and their read commands.

/// Tools whose frozen decision is made per call from their `command`
/// argument rather than from the tool name, paired with the commands that
/// only read. The dispatcher lets a listed command through and refuses every
/// other value, including a missing or unknown command, so the tool's
/// adapter never learns about posture.
///
/// `memory` (the Anthropic memory_20250818 adapter, opt-in via
/// `MOOTX01_MEMORY_TOOL=1`): `view` lists a directory or reads a file;
/// `create`, `str_replace`, `insert`, `delete`, and `rename` capture or
/// withdraw drawers.
pub const FROZEN_READ_COMMANDS: &[(&str, &[&str])] = &[("memory", &["view"])];
