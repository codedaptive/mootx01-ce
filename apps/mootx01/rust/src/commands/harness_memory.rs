//! commands/harness_memory.rs — `mootx01 enable/disable harness-memory` and
//! `mootx01 hook-capture` implementation.
//!
//! Harness Memory Mode routes Claude Code's in-session memory writes into the
//! MOOTx01 estate rather than to `~/.claude/projects/*/memory/` on disk.
//!
//! Three moving parts:
//!   1. **Settings** — disables Claude Code's built-in auto-memory
//!      (`autoMemoryEnabled: false` in `~/.claude/settings.json`) and installs
//!      a PreToolUse hook that intercepts Write/Edit/MultiEdit calls targeting
//!      the project-memory directory.
//!   2. **Sentinel block** — merges governance text into `~/.claude/CLAUDE.md`
//!      so the harness learns the correct MCP verbs at session start.
//!   3. **Capture hook** — `mootx01 hook-capture` reads the Claude Code
//!      PreToolUse stdin payload, posts the memory to the estate, then denies
//!      the disk write with a teaching message. If the daemon is unreachable,
//!      it allows the disk write (losing the memory is worse than a stray file;
//!      the ingest sweep picks up stragglers).
//!
//! Metric emit points (consumed by observability wiring):
//!   - `harness_memory.enable` — on successful enable
//!   - `harness_memory.disable` — on successful disable
//!   - `harness_memory.ingest.filed` / `.matched` / `.removed` / `.skipped`
//!   - `harness_memory.restore.written`
//!   - `harness_memory.capture.ok` / `.fallback` / `.bypass`  (hook-capture)
//!
//! Each piece lives in its own file under `harness_memory/`. This file is their
//! index: `mod` lines and the re-exports that keep every
//! `commands::harness_memory::<name>` path resolving.

// An index of mod lines and re-exports only, so it may pass 150 lines (small-files rule).

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

mod extract_subject;
pub use extract_subject::extract_subject;

// ─── Time utilities ──────────────────────────────────────────────────────────

mod now_iso8601;
pub(crate) use now_iso8601::now_iso8601;
mod unix_secs_to_iso8601;
pub(crate) use unix_secs_to_iso8601::unix_secs_to_iso8601;

// ─── DaemonHttp trait (seam for unit testing) ────────────────────────────────

mod daemon_http;
pub use daemon_http::DaemonHttp;
mod live_daemon;
pub use live_daemon::LiveDaemon;
mod daemon_http_for_live_daemon;

// ─── Hook-path HTTP client ───────────────────────────────────────────────────

mod hook_timeout_secs;
pub use hook_timeout_secs::{HOOK_CONNECT_TIMEOUT_SECS, HOOK_READ_TIMEOUT_SECS};
mod hook_post_frame;
use hook_post_frame::hook_post_frame;
mod hook_live_daemon;
pub use hook_live_daemon::HookLiveDaemon;
mod daemon_http_for_hook_live_daemon;

mod merge_settings;
pub use merge_settings::merge_settings;
mod unmerge_settings;
pub use unmerge_settings::unmerge_settings;
mod entry_owns_hook;
use entry_owns_hook::entry_owns_hook;
mod hook_entry_present;
use hook_entry_present::hook_entry_present;

// ─── CLAUDE.md sentinel block ────────────────────────────────────────────────

mod sentinel_content;
use sentinel_content::{SENTINEL_BEGIN, SENTINEL_CONTENT, SENTINEL_END};
mod has_sentinel;
pub use has_sentinel::has_sentinel;
mod install_sentinel;
pub use install_sentinel::install_sentinel;
mod remove_sentinel;
pub use remove_sentinel::remove_sentinel;

// ─── Hook script template ────────────────────────────────────────────────────

mod hook_script_content;
pub use hook_script_content::hook_script_content;

// ─── Settings file I/O helpers ───────────────────────────────────────────────

mod parse_settings;
use parse_settings::parse_settings;
mod read_settings;
pub use read_settings::read_settings;
mod write_settings;
pub use write_settings::write_settings;
mod backup_settings;
pub use backup_settings::backup_settings;

// ─── MCP call helpers ────────────────────────────────────────────────────────

mod estate_record;
use estate_record::EstateRecord;
mod daemon_call_error;
pub use daemon_call_error::DaemonCallError;
mod daemon_call_error_display;
mod call_tool;
use call_tool::call_tool;
mod estate_file;
use estate_file::estate_file;
mod parse_estate_record;
use parse_estate_record::parse_estate_record;
mod estate_get;
use estate_get::estate_get;
mod estate_get_batch;
use estate_get_batch::estate_get_batch;
mod estate_list;
use estate_list::estate_list;

// ─── Restore front matter ────────────────────────────────────────────────────

mod front_matter_keys;
pub use front_matter_keys::FRONT_MATTER_GENERATED_INDEX_KEY;
use front_matter_keys::FRONT_MATTER_ID_KEY;
mod line_offset;
use line_offset::line_offset;
mod front_matter_inject;
pub use front_matter_inject::front_matter_inject;
mod front_matter_inject_field;
pub use front_matter_inject_field::front_matter_inject_field;
mod front_matter_strip;
pub use front_matter_strip::front_matter_strip;
mod front_matter_strip_field;
pub use front_matter_strip_field::front_matter_strip_field;

// ─── Path analysis (for hook-capture) ────────────────────────────────────────

mod is_harness_memory_path;
pub use is_harness_memory_path::is_harness_memory_path;
mod parse_harness_path;
pub use parse_harness_path::parse_harness_path;
mod memory_kind;
use memory_kind::memory_kind;

// ─── Ingest ──────────────────────────────────────────────────────────────────

mod ingest_result;
pub use ingest_result::IngestResult;
mod ingest_project;
use ingest_project::ingest_project;
mod ingest_action;
use ingest_action::IngestAction;
mod determine_ingest_action;
use determine_ingest_action::determine_ingest_action;
mod scan_projects;
use scan_projects::scan_projects;

// ─── Restore ─────────────────────────────────────────────────────────────────

mod restore_memories;
use restore_memories::restore_memories;
mod offer_restore;
use offer_restore::offer_restore;
mod ask_restore_project;
use ask_restore_project::ask_restore_project;
mod discover_restore_records;
use discover_restore_records::discover_restore_records;
mod parse_restore_location;
use parse_restore_location::parse_restore_location;
mod regenerate_memory_index;
use regenerate_memory_index::regenerate_memory_index;

// ─── Uninstall helper ────────────────────────────────────────────────────────

mod hook_script_path_for_home;
use hook_script_path_for_home::hook_script_path_for_home;
mod remove_harness_state;
pub use remove_harness_state::remove_harness_state;

mod enable;
pub use enable::enable;
mod enable_failure;
pub use enable_failure::EnableFailure;
mod enable_decision;
mod decide_enable;
mod enable_summary;
mod apply_settings;
mod install_hook_script;
use install_hook_script::install_hook_script;
mod disable;
pub use disable::disable;
mod disable_steps;
use disable_steps::disable_steps;
mod harness_step;
pub use harness_step::HarnessStep;
mod harness_step_failure;
pub use harness_step_failure::HarnessStepFailure;
mod disable_step_line;
use disable_step_line::disable_step_line;
mod disable_decision;
use disable_decision::DisableDecision;
mod decide_disable;
use decide_disable::decide_disable;
mod hook_capture;
pub use hook_capture::hook_capture;
mod hook_decide;
use hook_decide::hook_decide;
mod capture_decision;
use capture_decision::capture_decision;
mod allow_json;
use allow_json::allow_json;
mod deny_json;
use deny_json::deny_json;
mod teaching_message_with_location;
use teaching_message_with_location::teaching_message_with_location;

// ─── Ingest sweep (called from enable and re-enable) ─────────────────────────

mod run_ingest_sweep;
use run_ingest_sweep::run_ingest_sweep;
mod sweep_step;
use sweep_step::SweepStep;
mod project_memory_dir;
use project_memory_dir::project_memory_dir;
mod is_hidden_or_traversal;
use is_hidden_or_traversal::is_hidden_or_traversal;

#[cfg(test)]
mod tests;
