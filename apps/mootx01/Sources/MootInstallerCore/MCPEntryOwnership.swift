// MCPEntryOwnership.swift
//
// MCP connection ownership and install-moment dedupe.
//
// Two install moments can wire a client's MCP connection: the CLI installer
// (this binary) and the Claude Code plugin (`mootx01@mootx01`, a declarative
// manifest with no install-time script). When both are present, the plugin
// is the preferred connection owner (§1) and the installer must detect it,
// skip writing a competing direct entry, and clean up any direct entry a
// PRIOR install wrote — but only when that entry is confirmed to be ours and
// on the default database (§4). An entry carrying a data-dir/estate override
// (a development rig, or any other explicitly-scoped install) is reported by
// name and path and never auto-removed; silently deleting someone's
// dev-rig wiring is worse than leaving a stale entry behind.
//
// MCPEntryClassifier.swift is the single, shared classification used by the CLI
// installer's act-mode dedupe (Installer.dedupeDirectEntry, InstallCommand),
// its ownership-aware uninstall path (Installer.uninstall), and the
// upgrade's Codex direct-entry cleanup
// (Installer.cleanupRedundantCodexDirectEntry). The plugin's
// SessionStart hook (a Python script the packager generates)
// implements the same "our server name present" detection independently
// in Python — it is read-only and never edits config, so it does not need
// (and cannot easily share) this Swift classifier; keep the two in sync by
// hand if the ownership rule ever changes.

import Foundation

/// Ownership classification for an existing direct `mcpServers.<name>` (or
/// equivalent per-format) MCP entry.
public enum MCPEntryOwnership: Equatable, Sendable {
    /// Our server name, and no data-dir/estate env override. Mechanically on
    /// the default database by construction (`serve` resolves the default
    /// data dir unless overridden) — safe for the installer to replace or
    /// remove.
    case oursDefault
    /// Carries an env override pointing at a non-default data dir/estate
    /// (e.g. a development rig). Never auto-removed or auto-replaced;
    /// callers report it by name and path instead. `reason` names the
    /// specific override(s) found, for the printed report.
    case foreign(reason: String)
}
