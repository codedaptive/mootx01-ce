//! cli.rs — argv → typed Command, help text, exit-code policy.
//!
//! Hand-rolled parsing (no clap) per house style: help text is part of the
//! CLI surface spec (§7), and usage errors
//! must exit 64 (§5). Parsing is pure — argv in, Result<Command, UsageError>
//! out — so the whole surface is unit-testable.
//!
//! Bare invocation: `resolve_argv0_dispatch` runs BEFORE `parse` (main.rs)
//! and turns a bare `mootx01` whose stdin is a pipe into `serve`, so an MCP
//! client entry written as `{"command": "mootx01", "args": []}` starts the
//! server. A bare `mootx01` on a terminal reaches `parse` with an empty
//! slice, which returns `Command::Help`: root usage on stdout, exit 0. Both
//! behaviours apply on every OS.
//!
//! argv0 dispatch (`resolve_argv0_dispatch`): three routes, evaluated in
//! this order:
//!
//! 1. `mootx01-botLink`: NAMESPACING route — prepend `"botlink"` to
//!    the raw args regardless of whether args is empty or not. A leading
//!    explicit `"botlink"` is left untouched (no double-prepend). This fires
//!    for ARGS-CARRYING invocations too: `mootx01-botLink ping` becomes
//!    `["botlink","ping"]`. Evaluated FIRST because it applies unconditionally.
//!
//! 2. `mootx01-proxy`: BARE-INVOCATION default — fires only when args is
//!    empty AND the basename matches. ProxyCommand takes no subcommands so the
//!    bare-only default is the whole surface; explicit args always pass through
//!    unchanged.
//!
//! 3. Bare pipe → `serve`: fires only when args is empty, neither basename
//!    route matched, and stdin is not a terminal. Explicit args are never
//!    routed to `serve`.
//!
//! Route 3 is not gated by OS: every Rust build compiles `serve`.

#[path = "parse_manager_lane.rs"]
mod parse_manager_lane;
pub use parse_manager_lane::ManagerLaneSub;
use parse_manager_lane::parse_manager_lane;

mod args;
mod bot_link_sub;
mod command;
mod db_command;
mod existing_db_arg;
mod expect_help_or_end;
mod facts_command;
mod help_for;
mod http_mode;
mod install_depth_arg;
mod invocation_names;
mod location;
mod models_command;
mod parse;
mod parse_botlink;
mod parse_botlink_call;
mod parse_botlink_rpc;
mod parse_db;
mod parse_disable;
mod parse_drain;
mod parse_dream;
mod parse_enable;
mod parse_facts;
mod parse_install;
mod parse_jev_judge;
mod parse_models;
mod parse_preference;
mod parse_proxy;
mod parse_query;
mod parse_recall_setting;
mod parse_reindex;
mod parse_serve;
mod parse_uninstall;
mod parse_unlock;
mod parse_upgrade;
mod preference_command;
mod read_long_option;
mod reindex_lanes;
mod resolve_argv0_dispatch;
mod root_usage;
mod subcommand_usage;
mod take_positional;
mod unexpected;
mod usage_error;
mod usage_error_display;

#[cfg(test)]
mod cli_test_support;

pub use bot_link_sub::BotLinkSub;
pub use command::Command;
pub use db_command::DbCommand;
pub use existing_db_arg::ExistingDbArg;
pub use facts_command::FactsCommand;
pub use http_mode::HttpMode;
pub use install_depth_arg::InstallDepthArg;
pub use invocation_names::{BOTLINK_INVOCATION_NAME, PROXY_INVOCATION_NAME};
pub use location::Location;
pub use models_command::ModelsCommand;
pub use parse::parse;
pub use reindex_lanes::REINDEX_LANES;
pub use preference_command::PreferenceCommand;
pub use resolve_argv0_dispatch::resolve_argv0_dispatch;
pub use root_usage::root_usage;
pub use subcommand_usage::subcommand_usage;
pub use usage_error::UsageError;

use args::Args;
use expect_help_or_end::expect_help_or_end;
use help_for::help_for;
use parse_botlink::parse_botlink;
use parse_botlink_call::parse_botlink_call;
use parse_botlink_rpc::parse_botlink_rpc;
use parse_db::parse_db;
use parse_disable::parse_disable;
use parse_drain::parse_drain;
use parse_dream::parse_dream;
use parse_enable::parse_enable;
use parse_facts::parse_facts;
use parse_install::parse_install;
use parse_jev_judge::parse_jev_judge;
use parse_models::parse_models;
use parse_preference::parse_preference;
use parse_proxy::parse_proxy;
use parse_query::parse_query;
use parse_recall_setting::parse_recall_setting;
use parse_reindex::parse_reindex;
use parse_serve::parse_serve;
use parse_uninstall::parse_uninstall;
use parse_unlock::parse_unlock;
use parse_upgrade::parse_upgrade;
use read_long_option::read_long_option;
use take_positional::take_positional;
use unexpected::unexpected;
