// SetupViewModel+ClientItems.swift
//
// SetupViewModel's detect-time rows: the already-wired predicate and the
// client rows with pre-selection.

import Foundation
import MootInstallerCore

extension SetupViewModel {
    /// A direct entry or an owning plugin makes the client already wired.
    nonisolated static func isAlreadyWired(_ client: MCPClient, homeDirectory: URL) -> Bool {
        client.wired(homeDirectory: homeDirectory)
            || PluginDetector.ownsConnection(clientID: client.id, homeDirectory: homeDirectory)
    }

    /// Builds rows from the supplied home, preselecting only detected clients
    /// without a direct entry or an owning plugin.
    nonisolated static func clientItems(for clients: [MCPClient], homeDirectory: URL) -> [ClientItem] {
        clients.map { client in
            let detected = client.isPresent(homeDirectory: homeDirectory)
            let alreadyWired = isAlreadyWired(client, homeDirectory: homeDirectory)
            return ClientItem(
                client: client,
                isSelected: detected && !alreadyWired,
                isDetected: detected,
                isAlreadyWired: alreadyWired)
        }
    }
}
