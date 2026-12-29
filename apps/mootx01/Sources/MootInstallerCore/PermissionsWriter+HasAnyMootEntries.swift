// PermissionsWriter+HasAnyMootEntries.swift
//
// Whether a settings file already carries a mootx01 permission entry.

import Foundation

extension PermissionsWriter {
    /// `true` if `settingsURL` exists and already carries at least one
    /// `mcpPrefix`/`pluginMcpPrefix` entry in any tier. Used to gate
    /// permission-migration passes that should only ever CONVERGE an
    /// existing mootx01 Claude Code integration, never create one from
    /// nothing for a user who never selected Claude Code as an install
    /// target (mirrors `DepthInstaller.hostsWithExistingPluginDirectory`'s
    /// "only converge what already exists" discipline for plugin
    /// rematerialization).
    public static func hasAnyMootEntries(at settingsURL: URL) -> Bool {
        guard let root = try? readSettings(at: settingsURL), !root.isEmpty else { return false }
        guard let permissions = root["permissions"] as? [String: Any] else { return false }
        for key in ["allow", "ask", "deny"] {
            guard let list = permissions[key] as? [String] else { continue }
            if list.contains(where: { $0.hasPrefix(mcpPrefix) || $0.hasPrefix(pluginMcpPrefix) }) {
                return true
            }
        }
        return false
    }
}
