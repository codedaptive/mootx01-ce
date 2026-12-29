// DirectEntryDedupeOutcome.swift
//
// The outcome of `Installer.dedupeDirectEntry`.

import Foundation

/// Outcome of `Installer.dedupeDirectEntry` (plugin-owned MCP connections: install-time
/// dedupe when a client's plugin already owns the connection).
public enum DirectEntryDedupeOutcome: Equatable, Sendable {
    /// No existing direct entry (or the config format isn't a dedupe target
    /// yet) — nothing to do.
    case none
    /// An existing direct entry was `.oursDefault`; removed so the plugin is
    /// the sole connection.
    case removedOursDefault
    /// An existing direct entry is `.foreign` (env override) — reported by
    /// name and path, never auto-removed.
    case retainedForeign(reason: String, path: String)
}
