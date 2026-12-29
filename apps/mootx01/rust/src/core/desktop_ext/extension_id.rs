//! `EXTENSION_ID`, the id every Claude Desktop install path shares.

/// Stable extension id. Every install path (this installer, a `.mcpb`
/// double-click, the marketplace) MUST use the same id/name so Desktop
/// collapses them to a single entry rather than showing duplicates.
///
/// NOT arbitrary: Desktop derives ids for sideloaded bundles as
/// `local.mcpb.<sanitized author.name>.<sanitized manifest.name>` (lowercased,
/// spaces→dashes) and its install-from-file path REJECTS an id that doesn't
/// match ("Extension identity mismatch"). author.name "Codedaptive" + name
/// "mootx01" derive exactly this constant — so the manifest's author/name
/// in `desktop_ext/install.rs` must never change without re-deriving this id
/// (verified against the Desktop app's own install code, Windows 1.14271).
pub const EXTENSION_ID: &str = "local.mcpb.codedaptive.mootx01";
