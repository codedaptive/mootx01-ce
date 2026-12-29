//! commands/uninstall.rs — §4.3: remove mootx01 from MCP clients.
//!
//! Reverse of install: backup each config before touching it (§4.2 backups
//! apply to uninstall too), remove the entry per format, revoke Claude Code
//! permissions. A FULL uninstall (no --target) then offers to remove the
//! user's data — the estate databases (default + named) and the moot-mgr
//! history store — behind an explicit typed-'yes' confirmation, and moves
//! it to the platform trash (macOS Trash / Recycle Bin / XDG trash) rather
//! than hard-deleting, so the user has a recovery window. `--purge`
//! pre-selects removal for automation; `--purge --yes` skips the prompt
//! entirely. A targeted uninstall never touches data.

mod claude_settings_paths;
mod config_paths;
mod data_decision;
mod data_inventory;
mod data_trash_targets;
mod decide_data_removal;
mod external_estate_files;
mod inside_tree_stop;
mod local_claude_code_wired;
mod location_allows_global;
mod location_allows_local;
mod pick_wired;
mod remove_install_tree;
mod remove_one;
mod remove_placed_binary;
mod remove_user_data;
mod removed_paths;
mod run;
mod teardown;
mod trash_name;
mod wired_clients;

pub use run::run;
pub(crate) use data_decision::DataDecision;
pub(crate) use data_inventory::data_inventory;
pub(crate) use decide_data_removal::decide_data_removal;
pub(crate) use trash_name::trash_name;

use claude_settings_paths::claude_settings_paths;
use config_paths::config_paths;
use data_trash_targets::data_trash_targets;
use external_estate_files::external_estate_files;
use inside_tree_stop::inside_tree_stop;
use local_claude_code_wired::local_claude_code_wired;
use location_allows_global::location_allows_global;
use location_allows_local::location_allows_local;
use pick_wired::pick_wired;
use remove_install_tree::remove_install_tree;
use remove_one::remove_one;
use remove_placed_binary::remove_placed_binary;
use remove_user_data::remove_user_data;
use removed_paths::removed_paths;
use teardown::teardown;
use wired_clients::wired_clients;

#[cfg(test)]
mod tests;
