// DepthInstaller+RefreshStrandedPluginCache.swift
//
// Refreshes Claude Code's cached copy of the mootx01 plugin.

import Foundation

extension DepthInstaller {
    /// The Claude Code plugin registry id this installer manages. Shared by
    /// the stranded-cache refresh and (eventually) any other Claude-Code-
    /// specific plugin-identity lookup.
    static let claudeCodePluginID = "mootx01@mootx01"

    /// Claude Code loads plugins from a cache snapshot
    /// (`~/.claude/plugins/installed_plugins.json`) that pins `installPath`
    /// + `version` at install time — it does NOT re-read the marketplace
    /// directory on every launch. Rewriting `~/.claude/mootx01-plugin` in `installPlugin`
    /// (a fresh package, current transport) does nothing to that cache: a
    /// user who already has the plugin installed keeps whatever snapshot
    /// Claude Code cached — potentially the OLD stdio manifest — no matter
    /// how many times `mootx01 install`/`upgrade` rewrites the on-disk
    /// package, until something explicitly tells Claude Code to refresh it.
    ///
    /// If the plugin is NOT yet installed, there is no stale cache to
    /// refresh: the marketplace registration just performed is sufficient —
    /// Claude Code discovers and installs fresh (reading the CURRENT
    /// package) the next time it loads.
    ///
    /// If it IS already installed, ask the live `claude` CLI to refresh its
    /// cached copy (`claude plugin update <id>`, default scope `user` —
    /// matches where `registerClaudeCodeMarketplace` registers). Never fails
    /// the install over this: a missing CLI or a nonzero exit only yields a
    /// one-line instruction asking the user to run the refresh themselves,
    /// then restart Claude Code.
    ///
    /// Returns the user-facing line the CALLER prints, or nil when the
    /// plugin was never installed (nothing to say). The success line exists
    /// because `claude plugin update` refreshes the ON-DISK cache only; a
    /// running Claude Code session keeps the previous plugin snapshot loaded
    /// until it is restarted. Returning the message instead of printing it
    /// here keeps the line unit-testable via the fake runner.
    ///
    /// - Parameter claudeCLIRunner: injectable seam so this is testable
    ///   without shelling out to a real `claude` binary.
    static func refreshStrandedPluginCache(
        homeDirectory: URL,
        claudeCLIRunner: ClaudeCLIRunning
    ) -> String? {
        guard let entry = PluginDetector.installedEntry(
            pluginID: claudeCodePluginID, homeDirectory: homeDirectory
        ) else {
            return nil
        }
        guard claudeCLIRunner.run(arguments: ["plugin", "update", claudeCodePluginID]) else {
            return "  ⓘ Could not refresh the cached mootx01 plugin automatically — run `claude plugin update \(claudeCodePluginID)` yourself, then restart Claude Code."
        }
        // `claude plugin update` compares manifest VERSIONS only: a package
        // rewritten under the same version (for example, a server-key change with
        // no version bump) reports
        // "already at the latest version" and leaves the stale cache in
        // place. So compare the cached copy's MCP manifest with the package
        // just materialised, and when they differ reinstall through the CLI,
        // which rebuilds the cache from the current package.
        if cachedManifestDiffers(entry: entry, homeDirectory: homeDirectory) {
            // `claude plugin install` is an activation: it writes
            // `enabledPlugins[id] = true`, and the uninstall before it drops
            // the entry, so a user who deliberately turned the plugin off
            // would come out of a routine upgrade with it on again. Read the
            // recorded decision first and put it back after the rebuild; the
            // cache is fresh either way, and the plugin stays exactly as the
            // user left it. `mootx01 install` is how they turn it back on.
            let recordedDisable = PluginDetector.recordedPluginDisable(
                pluginID: claudeCodePluginID, homeDirectory: homeDirectory)
            guard claudeCLIRunner.run(arguments: ["plugin", "uninstall", claudeCodePluginID]),
                  claudeCLIRunner.run(arguments: ["plugin", "install", claudeCodePluginID]) else {
                return "  ⓘ The cached mootx01 plugin is stale under the same version — run `claude plugin uninstall \(claudeCodePluginID)` then `claude plugin install \(claudeCodePluginID)` yourself, then restart Claude Code."
            }
            if recordedDisable {
                do {
                    try writePluginEnabled(false, pluginID: claudeCodePluginID, homeDirectory: homeDirectory)
                } catch {
                    return "  ⓘ Claude Code plugin cache refreshed, but your recorded disable could not be restored (\(error.localizedDescription)) — run `claude plugin disable \(claudeCodePluginID)` yourself if you want it to stay off."
                }
                return "  ✓ Claude Code plugin cache refreshed; the plugin stays disabled as your settings record — run `mootx01 install` to turn it back on."
            }
        }
        return "  ✓ Claude Code plugin cache refreshed — restart Claude Code (start a new session) to load the updated plugin."
    }

    /// Write `enabledPlugins[pluginID] = value` into `~/.claude/settings.json`,
    /// keeping every other key. A settings file that exists but is not valid
    /// JSON is left untouched (same posture as the marketplace registration:
    /// never overwrite a user's settings with an empty document). Used by the
    /// cache refresh to restore a recorded disable after `claude plugin
    /// install` enabled the plugin.
    static func writePluginEnabled(_ value: Bool, pluginID: String, homeDirectory: URL) throws {
        let fm = FileManager.default
        let claudeDir = homeDirectory.appendingPathComponent(".claude", isDirectory: true)
        let settingsURL = claudeDir.appendingPathComponent("settings.json", isDirectory: false)
        var root: [String: Any] = [:]
        if fm.fileExists(atPath: settingsURL.path) {
            let data = try Data(contentsOf: settingsURL)
            guard let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return }
            root = obj
        } else {
            try fm.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        }
        var enabled = root["enabledPlugins"] as? [String: Any] ?? [:]
        enabled[pluginID] = value
        root["enabledPlugins"] = enabled
        let out = try JSONSerialization.data(withJSONObject: root, options: [.prettyPrinted, .sortedKeys])
        try out.write(to: settingsURL, options: .atomic)
    }

    /// True when the cached plugin copy's `.mcp.json` differs from the
    /// package on disk. An unreadable cache reads as different (it must be
    /// rebuilt); an unreadable package reads as not different (nothing to
    /// compare against, and `refreshStrandedPluginCache` already ran `claude plugin update`).
    static func cachedManifestDiffers(entry: [String: Any], homeDirectory: URL) -> Bool {
        let claudeHome = homeDirectory.appendingPathComponent(".claude", isDirectory: true)
        guard let installPath = entry["installPath"] as? String else { return false }
        let cacheRoot = installPath.hasPrefix("/")
            ? URL(fileURLWithPath: installPath)
            : claudeHome.appendingPathComponent("plugins", isDirectory: true).appendingPathComponent(installPath)
        let packageManifest = claudeHome.appendingPathComponent("mootx01-plugin/.mcp.json")
        guard let package = try? Data(contentsOf: packageManifest) else { return false }
        guard let cached = try? Data(contentsOf: cacheRoot.appendingPathComponent(".mcp.json")) else { return true }
        return cached != package
    }
}
