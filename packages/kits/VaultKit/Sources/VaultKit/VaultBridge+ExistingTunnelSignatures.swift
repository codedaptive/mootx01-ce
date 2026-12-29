import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.existingTunnelSignatures, the signatures of existing references tunnels for dedup.
extension VaultBridge {

    /// The stable signatures of existing `.references` tunnels, each as its
    /// UTF-8 bytes, so a re-import does not duplicate them.
    func existingTunnelSignatures(
        handle: EstateHandle,
        wings: Set<String>
    ) async throws -> Set<[UInt8]> {
        var signatures: Set<[UInt8]> = []
        for wing in wings {
            let tunnels = try await kit.recallTunnels(handle, wing: wing)
            for tunnel in tunnels where tunnel.kind == .references {
                signatures.insert(Array(DrawerMapping.tunnelSignature(
                    sourceWing: tunnel.sourceWing,
                    sourceRoom: tunnel.sourceRoom,
                    targetRoom: tunnel.targetRoom,
                    label: tunnel.label,
                    kind: tunnel.kind
                ).utf8))
            }
        }
        return signatures
    }
}
