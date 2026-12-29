//! Codex stable-field lifecycle hook adapter for the Linux/Windows binary.
//! Never reads transcript_path; state is user-private and removed at SessionEnd.
//!
//! Also provides:
//! - `run_doctor()` — Codex/MOOT posture diagnostics
//! - `run_import_chronicle()` — Chronicle Markdown importer
//!
//! Each piece lives in its own file under `codex_memory/`; this file is their index.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod chronicle_estate_file;
use chronicle_estate_file::chronicle_estate_file;
mod chronicle_index;
use chronicle_index::ChronicleIndex;
mod write_chronicle_index;
use write_chronicle_index::write_chronicle_index;
use crate::core::home_dir::home_dir;
mod relative_chronicle_path;
use relative_chronicle_path::relative_chronicle_path;
mod resolve_codex_home;
use resolve_codex_home::resolve_codex_home;
mod run_doctor;
pub use run_doctor::run_doctor;
mod posture_text;
use posture_text::posture_text;
mod run_hook;
pub use run_hook::run_hook;
mod state_path;
use state_path::state_path;
mod run_import_chronicle;
pub use run_import_chronicle::run_import_chronicle;
mod system_time_to_iso8601;
use system_time_to_iso8601::system_time_to_iso8601;
mod utc_now_iso8601;
use utc_now_iso8601::utc_now_iso8601;
mod toml_value;
pub use toml_value::toml_value;
mod walk_markdown_files;
pub use walk_markdown_files::walk_markdown_files;

#[cfg(test)]
mod tests;
