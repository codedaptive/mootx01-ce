//! core/depth.rs — index of the integration-depth feature (PLUGIN_PACKAGING_SPEC §4.4);
//! the pieces live in `core/depth/`.
//!
//! Three depths applied globally to every selected client:
//!   server  — Mode 1: MCP wiring only (shipping behaviour). No skills.
//!   skills  — Mode 2: server + write the canonical SKILL.md into the client's
//!             real skills dir (install-map skillUserPath, `~` expanded).
//!   plugin  — Mode 3: server + materialise the host's pre-generated native
//!             package into its local plugin dir; falls back to skills (and
//!             REPORTS the fallback) where no plugin format exists (§4.4 table).
//!
//! The depth is a TARGET: each client gets the most it supports, with any
//! fallback reported. This is the non-Apple installer vertical; the Swift
//! vertical (MootInstallerCore/DepthInstaller*.swift) implements the identical
//! behaviour independently. No FFI — both read the same embedded install
//! bundle (`src/embedded/install-bundle-v2.json`), the shared agreement substrate.
//!
//! The installer consumes pre-generated elements; it NEVER generates them
//! (spec §4 / Decision 3). The bundle is byte-sourced from the packager's generated output.

mod apply;
mod apply_codex_plugin;
mod backup_existing;
mod claude_cli_running;
mod codex_cli_home_matches;
mod codex_cli_running;
mod codex_installed_enabled;
mod depth_outcome;
mod expand_tilde;
mod inject_vault_env;
mod install_bundle;
mod install_depth;
mod install_map_host;
mod plugin_install_directory;
mod process_claude_cli_runner;
mod process_codex_cli_runner;
mod refresh_stranded_plugin_cache;
#[cfg(test)]
mod test_support;
mod write_skill;

pub use apply::apply;
pub use apply_codex_plugin::apply_codex_plugin;
pub use backup_existing::backup_existing;
pub use claude_cli_running::ClaudeCliRunning;
pub use codex_cli_home_matches::codex_cli_home_matches;
pub use codex_cli_running::CodexCliRunning;
pub use codex_installed_enabled::codex_installed_enabled;
pub use depth_outcome::DepthOutcome;
pub use expand_tilde::expand_tilde;
pub use install_bundle::InstallBundle;
pub use install_depth::InstallDepth;
pub use install_map_host::InstallMapHost;
pub use plugin_install_directory::plugin_install_directory;
pub use process_claude_cli_runner::ProcessClaudeCliRunner;
pub use process_codex_cli_runner::ProcessCodexCliRunner;
