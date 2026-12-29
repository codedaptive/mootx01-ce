// InstallConvergence+Plugins.swift
//
// Step 3 of the install routine: plugin packages rematerialized and an installed Codex plugin refreshed.

import AriaMCP
import Foundation
import MootInstallerCore
import MootProductIdentity

extension InstallConvergence {
    /// Step 3. Rematerialize every gated host's plugin package so the on-disk
    /// package (and, for Claude Code, the plugin cache) converges on what THIS
    /// binary's embedded bundle carries, and refresh an installed Codex plugin.
    /// No vault posture is passed: every plugin-capable host's package is
    /// HTTP-shaped, so it has no effect here; the vault posture lives in the
    /// resident daemon's own launchd environment, which the routine never
    /// rewrites.
    static func convergePluginPackages(home: URL, binaryPath: String, skipping: Set<String>) {
        if !skipping.contains("codex") {
            refreshInstalledCodexPlugin(home: home, binaryPath: binaryPath, runner: ProcessCodexPluginCLIRunner())
        }
        for host in DepthInstaller.hostsWithExistingPluginDirectory(homeDirectory: home)
        where host.id != "codex" && !skipping.contains(host.id) {
            do {
                // preserveRecordedPluginDisable: routine convergence, not a user
                // request to activate the plugin; an explicitly recorded
                // disable survives it.
                _ = try DepthInstaller.apply(
                    clientID: host.id, depth: .plugin, homeDirectory: home,
                    binaryPath: binaryPath, preserveRecordedPluginDisable: true)
                print("  ✓ \(host.displayName): plugin package rematerialized")
            } catch {
                print("  ✗ \(host.displayName): could not rematerialize plugin package: \(error)")
            }
        }
    }

    /// Consult Codex's registry even when no installer-owned directory exists.
    /// This also covers installations made directly from the public marketplace. `runner`
    /// lists and registers through the Codex CLI: `convergePluginPackages` passes the
    /// process-backed one, and `UpgradeCommand` passes the one its test seam resolves.
    static func refreshInstalledCodexPlugin(home: URL, binaryPath: String, runner: any CodexPluginCLIRunning) {
        do {
            switch try CodexPluginInstaller.apply(homeDirectory: home, binaryPath: binaryPath, upgradeOnly: true,
                                                  runner: runner) {
            case .plugin:
                print("  ✓ Codex: plugin refreshed — start a new session to load it.")
            case let .pluginFellBackToSkills(_, reason):
                print("  ⓘ Codex: \(reason)")
            default: break
            }
        } catch {
            print("  ✗ Codex: could not refresh plugin (non-fatal): \(error)")
        }
    }
}
