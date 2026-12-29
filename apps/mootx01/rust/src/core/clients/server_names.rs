//! The server entry names a client config carries: one table of two names, kept together.

/// The server entry name every **direct** (non-plugin) client config
/// carries.
pub const SERVER_NAME: &str = "mootx01";

/// The server entry name inside a generated **plugin package**'s MCP
/// manifest. In PLUGIN mode Claude Code uses `"memory"` as the server key,
/// giving tools the `mcp__plugin_mootx01_memory__*` prefix. Direct installs
/// (Cursor, Codex, Gemini, Continue) continue to use `SERVER_NAME`
/// (`"mootx01"`), so the two install paths carry distinct prefixes.
///
/// The generated packages are the authority for this value; it is mirrored
/// here so the installer has one place to read it instead of a literal at
/// each call site. `core::depth`'s `plugin_server_name_matches_generated_packages`
/// asserts the mirror still matches what the packager emits.
pub const PLUGIN_SERVER_NAME: &str = "memory";
