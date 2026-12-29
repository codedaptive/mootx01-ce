//! commands/enable.rs — `mootx01 enable <feature>` / `mootx01 disable <feature>`
//! and `mootx01 hook-capture` dispatch.
//!
//! On Linux/Windows the `memory-tool` feature is managed via
//! `~/.mootx01/features.env`. The `harness-memory` feature delegates to
//! `harness_memory`, which modifies `~/.claude/settings.json`, installs the
//! capture hook, and merges the governance sentinel into `~/.claude/CLAUDE.md`.
//!
//! Each piece lives in its own file under `enable/`; this file is their index.

use std::fs;
use std::process::ExitCode;

use super::harness_memory;

mod features_env_set;
use features_env_set::features_env_set;
mod run_disable;
pub use run_disable::run_disable;
mod run_enable;
pub use run_enable::run_enable;
mod run_hook_capture;
pub use run_hook_capture::run_hook_capture;

#[cfg(test)]
mod tests;
