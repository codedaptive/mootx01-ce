// PermissionsWriter+Merge.swift
//
// The allow-all write (`--grant-permissions`).

import Foundation

extension PermissionsWriter {
    /// Merge every tool entry into `permissions.allow` (the explicit
    /// `--grant-permissions` opt-in). Additive and idempotent. Writes both
    /// namespace prefixes (see `mergeTiered`'s doc comment) — the identical
    /// "matches zero calls through the other connection" defect applies
    /// here too.
    ///
    /// - Parameters:
    ///   - settingsURL: path to the `settings.json` file.
    ///   - toolNames: bare tool names from the live server surface.
    public static func merge(into settingsURL: URL, toolNames: [String]) throws {
        var root = try readSettings(at: settingsURL)
        var permissions = root["permissions"] as? [String: Any] ?? [:]
        var allow = permissions["allow"] as? [String] ?? []

        let existing = Set(allow)
        let entries = authorizedToolNames(from: toolNames)
            .flatMap { tool in allPrefixes.map { "\($0)\(tool)" } }
        for entry in entries where !existing.contains(entry) {
            allow.append(entry)
        }

        permissions["allow"] = allow
        root["permissions"] = permissions
        try writeSettings(root, to: settingsURL)
    }
}
