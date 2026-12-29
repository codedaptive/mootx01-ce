// DepthInstaller+RegisterClaudeCodeMarketplace.swift
//
// Registers the plugin directory as a Claude Code marketplace and enables it.

import Foundation

extension DepthInstaller {
    /// Register the just-materialised plugin dir as a local (directory-source)
    /// marketplace in `~/.claude/settings.json` and enable it, so Claude Code
    /// discovers and loads it. Writes `.claude-plugin/marketplace.json` in the
    /// plugin dir and MERGES the two settings keys (never clobbering the user's
    /// other marketplaces/plugins). Takes effect after a Claude Code restart.
    ///
    /// Enablement honours recorded user intent: when
    /// `preserveRecordedPluginDisable` is true and `enabledPlugins` already
    /// carries an EXPLICIT `false` for `mootx01@mootx01` — the state Claude
    /// Code records when the user disables the plugin — that decision
    /// survives: the entry is left `false` and only the marketplace
    /// registration is refreshed (so the package stays current for whenever
    /// the user re-enables it). An absent entry is NOT a recorded decision
    /// and enables under both settings, preserving default behavior for
    /// users who never expressed one.
    static func registerClaudeCodeMarketplace(
        pluginDir: URL,
        preserveRecordedPluginDisable: Bool
    ) throws {
        let market = "mootx01"
        let plugin = "mootx01"
        let fm = FileManager.default

        // 1. marketplace.json beside the plugin's plugin.json.
        let mpDir = pluginDir.appendingPathComponent(".claude-plugin", isDirectory: true)
        try fm.createDirectory(at: mpDir, withIntermediateDirectories: true)
        let marketplace: [String: Any] = [
            "name": market,
            "owner": ["name": "Codedaptive", "url": "https://mootx01.ai"],
            "plugins": [[
                "name": plugin,
                "source": "./",
                "description": "MOOTx01 — active long-term memory and a low-token reasoning substrate.",
            ]],
        ]
        let mpData = try JSONSerialization.data(
            withJSONObject: marketplace, options: [.prettyPrinted, .sortedKeys])
        try mpData.write(to: mpDir.appendingPathComponent("marketplace.json"), options: .atomic)

        // 2. Merge into ~/.claude/settings.json (the plugin dir's parent is the
        //    Claude Code home). Back up first; preserve every existing key.
        let settingsURL = pluginDir.deletingLastPathComponent()
            .appendingPathComponent("settings.json", isDirectory: false)
        var root: [String: Any] = [:]
        if fm.fileExists(atPath: settingsURL.path) {
            try Installer.backupExisting(at: settingsURL)
            let data = try Data(contentsOf: settingsURL)
            if let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
                root = obj
            } else {
                // File exists but is not valid JSON. Do NOT overwrite
                // with an empty dict — that destroys the user's settings.
                // The backup above preserves the original; skip silently.
                return
            }
        }
        var markets = root["extraKnownMarketplaces"] as? [String: Any] ?? [:]
        markets[market] = ["source": ["source": "directory", "path": pluginDir.path]]
        root["extraKnownMarketplaces"] = markets

        var enabled = root["enabledPlugins"] as? [String: Any] ?? [:]
        let pluginKey = "\(plugin)@\(market)"
        if preserveRecordedPluginDisable, (enabled[pluginKey] as? Bool) == false {
            // Recorded user disable — an upgrade-shaped convergence must not
            // override it. The key is left exactly as the user set it.
        } else {
            enabled[pluginKey] = true
        }
        root["enabledPlugins"] = enabled

        let out = try JSONSerialization.data(
            withJSONObject: root, options: [.prettyPrinted, .sortedKeys])
        try out.write(to: settingsURL, options: .atomic)
    }
}
