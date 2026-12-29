//! The MCP tool-name prefixes, one per namespace, and the write and read sets built from them.

pub(super) const PREFIX: &str = "mcp__mootx01__";

/// The MCP tool prefix Claude Code uses for calls routed through the
/// installed plugin (v1.1.0+: the plugin registers its server under the key
/// `"memory"`, so the prefix is `mcp__plugin_mootx01_memory__`).
pub(super) const PLUGIN_PREFIX: &str = "mcp__plugin_mootx01_memory__";

/// Legacy plugin prefix, for a plugin whose server key was `"mootx01"`, giving
/// `mcp__plugin_mootx01_mootx01__`. It is read for inheritance and cleared by
/// `revoke`, and grant paths never write it.
pub(super) const LEGACY_PLUGIN_PREFIX: &str = "mcp__plugin_mootx01_mootx01__";

/// Every namespace prefix a tool name must be written under.
pub(super) const ALL_PREFIXES: [&str; 2] = [PREFIX, PLUGIN_PREFIX];

/// Prefixes consulted when READING a tool's existing tier for
/// cross-namespace inheritance: `ALL_PREFIXES` plus the legacy plugin prefix.
/// A user's explicit allow/ask/deny recorded under the legacy prefix is a
/// decision about the capability, not about the string, so `grant_tiered`'s
/// inheritance must see it, or the classifier default on the current prefixes
/// would override it. This is READ-only: `ALL_PREFIXES` remains the WRITE set,
/// so a grant path never creates a new legacy entry; only `revoke` strips one
/// that already exists.
pub(super) const ALL_READ_PREFIXES: [&str; 3] = [PREFIX, PLUGIN_PREFIX, LEGACY_PLUGIN_PREFIX];
