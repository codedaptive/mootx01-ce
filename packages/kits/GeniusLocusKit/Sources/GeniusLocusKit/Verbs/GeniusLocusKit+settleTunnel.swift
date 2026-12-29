import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Settle a proposed tunnel through the mounted estate addressed by `handle`.
    /// Accept selects `.active`; reject selects `.withdrawn`. The existing
    /// LocusKit transaction updates lifecycle and the canonical `reviewedBy`
    /// ledger entry together. `reason` and `now` are forwarded unchanged;
    /// current LocusKit deliberately does not persist either value in tunnel ext.
    func settleTunnel(
        _ handle: EstateHandle,
        tunnelID: String,
        accept: Bool,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try requireMounted(handle, verb: "settleTunnel")
        let estate = try estate(for: handle)
        do {
            try await estate.respondToTunnel(
                id: tunnelID, accept: accept, changedBy: changedBy, reason: reason, now: now)
        } catch {
            throw remap(verb: "settleTunnel", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
