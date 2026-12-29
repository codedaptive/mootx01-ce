// PermissionsWriter+Remove.swift
//
// Removes every mootx01 permission entry on uninstall.

import Foundation

extension PermissionsWriter {
    public static func remove(from settingsURL: URL) throws {
        guard FileManager.default.fileExists(atPath: settingsURL.path) else { return }
        let data = try Data(contentsOf: settingsURL).strippingLeadingUTF8BOM
        guard !String(decoding: data, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            return
        }
        guard var root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw InstallerError.malformedConfig(
                path: settingsURL.path,
                detail: "existing settings file is not valid JSON; refusing to overwrite it."
            )
        }
        guard var permissions = root["permissions"] as? [String: Any] else { return }

        let removePrefixes = allPrefixes + [legacyPluginMcpPrefix]
        for key in ["allow", "ask", "deny"] {
            guard var list = permissions[key] as? [String] else { continue }
            list = list.filter { entry in
                !removePrefixes.contains { entry.hasPrefix($0) }
            }
            permissions[key] = list.isEmpty ? nil : list
        }
        root["permissions"] = permissions.isEmpty ? nil : permissions
        try writeSettings(root, to: settingsURL)
    }
}
