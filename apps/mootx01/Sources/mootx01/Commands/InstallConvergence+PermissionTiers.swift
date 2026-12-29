// InstallConvergence+PermissionTiers.swift
//
// Step 4 of the install routine: existing ARIA tool permissions re-tiered and completed.

import AriaMCP
import Foundation
import MootInstallerCore
import MootProductIdentity

extension InstallConvergence {
    /// Step 4. Only touches `~/.claude/settings.json` when it already carries
    /// at least one of our permission entries (`PermissionsWriter.hasAnyMootEntries`):
    /// never creates a Claude Code integration that was never installed. Runs
    /// the two-pass composition install runs: `migrateTiers` moves an entry
    /// found in ask to its current default when that default is allow or deny
    /// (`PermissionsWriter.migrationTarget`), and never moves an existing
    /// allow or deny grant, so an upgrade never tightens one; then
    /// `mergeTiered` adds anything still missing (a tool added to the surface
    /// since the last install or upgrade).
    static func migratePermissionTiers(home: URL) {
        let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        guard PermissionsWriter.hasAnyMootEntries(at: settingsURL) else { return }
        let toolNames = ToolProjection.tools().map(\.name)
        do {
            let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
            if moved > 0 {
                print("  ✓ Re-tiered \(moved) existing ARIA tool permission(s) to the current default")
            }
            let added = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
            if added.allow + added.ask + added.deny > 0 {
                print("  ✓ Added \(added.allow + added.ask + added.deny) new ARIA tool permission(s)")
            }
        } catch {
            print("  ✗ Could not migrate Claude Code tool permissions: \(error)")
        }
    }
}
