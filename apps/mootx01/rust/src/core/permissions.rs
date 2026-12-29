//! core/permissions.rs — index of the Claude Code `permissions.allow`/`.ask`/`.deny`
//! writer; the pieces live in `core/permissions/`.
//!
//! The settings key is `permissions.allow` (nested under a `permissions`
//! object), NOT top-level `allowedTools`. Entries take the MCP-prefixed
//! form `mcp__mootx01__<tool_name>` for the direct connection, and
//! `mcp__plugin_mootx01_memory__<tool_name>` for calls routed through the
//! installed plugin (Claude Code plugin mode, v1.1.0+: the plugin registers
//! its server under the key `"memory"`, giving the concrete prefix
//! `mcp__plugin_mootx01_memory__`). A rule written for only one namespace
//! matches zero calls made through the other connection — every tier write
//! in this module covers BOTH.
//!
//! Tool names are derived at runtime from the linked aria-mcp library
//! (`tool_list::build_tool_list`), so the allow list can never drift from
//! the server's actual tool surface — no hardcoded name table for WHICH
//! tools exist. The TIER tables (`permissions/tier_tables.rs`, read by `classify`) are a different kind of
//! name table: they classify by verb semantics (read / additive-write /
//! allowed memory edit / other mutation / destructive), which cannot be
//! inferred from a generic pattern.
//!
//! The merge is additive and idempotent: existing entries are preserved,
//! ours are appended once — EXCEPT `migrate_tiers`, which moves an existing
//! `ask` entry of ours onto the current classification and never moves an
//! entry in `allow` or `deny` (see its doc comment). `revoke` strips all three
//! namespace prefixes, the legacy plugin prefix included, and leaves everything else.

mod authorized_names_owned;
mod classify;
mod explicitly_classified_tools;
mod grant;
mod grant_tiered;
mod has_any_moot_entries;
mod is_authorized_name;
mod migrate_tiers;
mod prefixes;
mod read_settings;
mod retired_tool_names;
mod revoke;
#[cfg(test)]
mod test_support;
mod tier;
mod tier_tables;
mod write_settings;

pub use classify::classify;
pub use explicitly_classified_tools::explicitly_classified_tools;
pub use grant::grant;
pub use grant_tiered::grant_tiered;
pub use has_any_moot_entries::has_any_moot_entries;
pub use migrate_tiers::migrate_tiers;
pub use revoke::revoke;
pub use tier::Tier;
