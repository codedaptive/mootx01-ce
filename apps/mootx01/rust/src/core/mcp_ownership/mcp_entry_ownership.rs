//! `McpEntryOwnership`, the classification of an existing direct MCP entry.

/// Ownership classification for an existing direct `mcpServers.<name>` (or
/// equivalent per-format) MCP entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpEntryOwnership {
    /// Our server name, and no data-dir/estate env override. Mechanically on
    /// the default estate by construction (`serve` opens the catalog's active
    /// estate unless `--db` selects another) — safe to replace or remove.
    OursDefault,
    /// Selects another estate with `--db` (e.g. a development rig), or has a
    /// shape this installer never writes. Never auto-removed or
    /// auto-replaced; the reason names what was found, for the printed report.
    Foreign(String),
}
