// SetupViewModel+ConvergenceGroups.swift
//
// SetupViewModel's convergence targets, per-client depth and depth groups.

import Foundation
import MootInstallerCore

extension SetupViewModel {
    /// Returns direct-entry and plugin-owned client ids in input order for
    /// convergence, regardless of detection or selection state. No subprocess runs.
    nonisolated static func convergenceTargetIDs(for clients: [ClientItem]) -> [String] {
        clients.filter(\.isAlreadyWired).map(\.client.id)
    }

    /// Uses plugin depth only when the client's plugin owns its connection;
    /// all other clients converge at server depth, never skills.
    nonisolated static func convergenceDepth(forClientID id: String, homeDirectory: URL) -> InstallDepth {
        PluginDetector.ownsConnection(clientID: id, homeDirectory: homeDirectory) ? .plugin : .server
    }

    /// Groups only already-wired rows, plugin first then server, omitting empty
    /// groups and preserving the input clients' order within each group.
    nonisolated static func convergenceGroups(
        for clients: [ClientItem], homeDirectory: URL
    ) -> [ConvergenceGroup] {
        let targetIDs = Set(convergenceTargetIDs(for: clients))
        let classified = clients.filter { targetIDs.contains($0.id) }.map { item in
            (item: item, depth: convergenceDepth(forClientID: item.id, homeDirectory: homeDirectory))
        }
        return [InstallDepth.plugin, .server].compactMap { depth -> ConvergenceGroup? in
            let items = classified.filter { $0.depth == depth }.map(\.item)
            guard !items.isEmpty else { return nil }
            return ConvergenceGroup(
                depth: depth,
                clientIDs: items.map(\.client.id),
                displayNames: items.map(\.client.displayName))
        }
    }
}
