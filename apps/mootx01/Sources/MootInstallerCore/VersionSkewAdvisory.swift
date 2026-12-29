// VersionSkewAdvisory.swift
//
// MCP connection ownership: plugin and binary version skew. Overview: MCPEntryOwnership.swift.

import Foundation

/// Advisory checked at daemon startup (and in `moot_estate_ping` /
/// `moot_estate_status`) when a plugin is detected: the plugin manifest
/// version is compared against the binary version and skew is reported. Checking at
/// runtime (rather than only at install time) catches skew regardless of
/// install order — plugin-then-binary or binary-then-plugin both leave a
/// point-in-time version pinned in `installed_plugins.json` that can drift
/// from the binary as either side upgrades independently.
public enum VersionSkewAdvisory {
    /// Compute the advisory string for `pluginID`, or `nil` when the plugin
    /// is not installed or its version matches `binaryVersion` exactly (no
    /// skew to report). Deterministic and side-effect-free — the daemon
    /// computes this once at startup and threads it into `ToolDispatcher`.
    ///
    /// Direction-aware: the remedy depends on WHICH side is newer.
    /// - Binary newer than plugin: the plugin bundle needs refreshing
    ///   (`mootx01 install` rewrites it; `claude plugin update` also works).
    /// - Plugin newer than binary: the binary needs upgrading
    ///   (`mootx01 upgrade` fetches the latest release).
    public static func compute(
        pluginID: String, binaryVersion: String, homeDirectory: URL
    ) -> String? {
        guard let pluginVersion = PluginDetector.installedVersion(
            pluginID: pluginID, homeDirectory: homeDirectory
        ), pluginVersion != binaryVersion else { return nil }

        if versionGreaterThan(binaryVersion, pluginVersion) {
            // Binary is ahead of the plugin — the plugin bundle is stale.
            // `mootx01 install` rewrites the bundle to the current version;
            // `claude plugin update mootx01@mootx01` does the same via Claude Code.
            return "binary \(binaryVersion) is newer than plugin \(pluginVersion) — refresh the plugin with `mootx01 install` or `claude plugin update mootx01@mootx01`"
        } else {
            // Plugin is ahead of the binary — the binary needs upgrading.
            return "plugin \(pluginVersion) expects binary ≥ \(pluginVersion); binary is \(binaryVersion) — run `mootx01 upgrade`"
        }
    }

    /// Compare two semver strings numerically, component by component.
    ///
    /// Returns `true` when `a > b`. Splits on "." and compares each component
    /// as an integer so "1.0.10" > "1.0.9" (string comparison would disagree).
    /// Missing trailing components are treated as 0 (e.g. "1.2" == "1.2.0").
    /// Returns `false` on parse failure or equality.
    /// Parse the leading decimal digits of a version component, ignoring any
    /// trailing prerelease/build suffix (e.g. "15-rc1" → 15, "0+meta" → 0).
    /// Returns nil only when the component has no leading digit, so a fully
    /// non-numeric component is still dropped (and the empty-parts guard fires).
    /// A plain `Int($0)` would drop the WHOLE "15-rc1" component, collapsing
    /// "1.0.15-rc1" to [1, 0] and misordering it against "1.0.11".
    private static func leadingInt(_ s: some StringProtocol) -> Int? {
        let digits = s.prefix(while: \.isNumber)
        return digits.isEmpty ? nil : Int(digits)
    }

    private static func versionGreaterThan(_ a: String, _ b: String) -> Bool {
        let aParts = a.split(separator: ".").compactMap { Self.leadingInt($0) }
        let bParts = b.split(separator: ".").compactMap { Self.leadingInt($0) }
        guard !aParts.isEmpty, !bParts.isEmpty else { return false }
        let len = max(aParts.count, bParts.count)
        for i in 0..<len {
            let aVal = i < aParts.count ? aParts[i] : 0
            let bVal = i < bParts.count ? bParts[i] : 0
            if aVal != bVal { return aVal > bVal }
        }
        return false // equal
    }
}
