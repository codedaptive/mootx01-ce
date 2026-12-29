//! core/merge.rs — format-dispatched client config merge (spec §4.2).
//!
//! Per-format behaviour:
//!   JSON  — parse, set `<servers_key>.<server>` (per-client key; opencode
//!           uses top-level `mcp`), write pretty + sorted keys. Blank file →
//!           `{}`; non-JSON content → refuse (never overwrite).
//!   TOML  — line-based `[mcp_servers.<server>]` table replace preserving all
//!           other lines verbatim; JSON-corruption fingerprint → refuse.
//!   YAML  — Continue's per-server file is written whole (it carries only the
//!           mootx01 entry). Hermes shared YAML is merged line-by-line under
//!           the `mcp_servers:` section via `merge_into_hermes_yaml`.
//!
//! Conformance (spec §7): TOML output is byte-equivalent to the Swift
//! implementation for the shared vectors; JSON is semantically equivalent
//! (Swift JSONSerialization and serde_json pretty-print differently — both
//! sorted-key, 2-space; key ordering and escaping match, separators differ
//! in whitespace only).
//!
//! The index of `merge/`, one item per file; helpers shared by several
//! pieces have files of their own.

mod classify_existing_json_entry;
mod dedupe_direct_entry;
mod direct_stdio_entry_for;
mod entry_for;
mod json_ownership_outcome;
mod merge_error;
mod merge_into_hermes_stdio_yaml;
mod merge_into_hermes_yaml;
mod merge_into_json_config;
mod merge_into_toml_config;
mod merge_into_toml_stdio_config;
mod read_hermes_text;
mod read_json_root;
mod read_toml_text;
mod remove_from_hermes_yaml;
mod remove_from_json_config;
mod remove_from_json_config_owned;
mod remove_from_toml_config;
mod removing_toml_table_lines;
mod replacing_hermes_block;
mod replacing_toml_table;
mod repoint_client_entries;
mod strip_bom;
#[cfg(test)]
mod test_support;
mod toml_basic_string;
mod write_continue_stdio_yaml;
mod write_continue_yaml;
mod write_json;

pub use dedupe_direct_entry::dedupe_direct_entry;
pub use direct_stdio_entry_for::direct_stdio_entry_for;
pub use entry_for::entry_for;
pub use json_ownership_outcome::JsonOwnershipOutcome;
pub use merge_error::MergeError;
pub use merge_into_hermes_stdio_yaml::merge_into_hermes_stdio_yaml;
pub use merge_into_hermes_yaml::merge_into_hermes_yaml;
pub use merge_into_json_config::merge_into_json_config;
pub use merge_into_toml_config::merge_into_toml_config;
pub use merge_into_toml_stdio_config::merge_into_toml_stdio_config;
pub use remove_from_hermes_yaml::remove_from_hermes_yaml;
pub use remove_from_json_config::remove_from_json_config;
pub use remove_from_json_config_owned::remove_from_json_config_owned;
pub use remove_from_toml_config::remove_from_toml_config;
pub use replacing_toml_table::replacing_toml_table;
pub(crate) use repoint_client_entries::repoint_client_entries;
pub(crate) use strip_bom::strip_bom;
pub(crate) use toml_basic_string::toml_basic_string;
pub use write_continue_stdio_yaml::write_continue_stdio_yaml;
pub use write_continue_yaml::write_continue_yaml;
