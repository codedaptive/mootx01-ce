import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Record `state` for the upgrade ticket. An `.accepted` finish first
    /// checks that the ticket's target profile is the work key's accepted
    /// result, else throws `DerivationStoreError.invalid`. A stale handle
    /// (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen` whatever the state.
    func finishProviderUpgrade(_ ticket: ProviderUpgradeTicket, for handle: EstateHandle,
                               state: ProviderUpgradeState, now: Int64) async throws {
        let storage = try openStorage(handle)
        if state == .accepted {
            guard let accepted = try await DerivationStore(storage: storage).accepted(workKey: ticket.workKey),
                  accepted.packageID == ticket.targetProfile.packageID,
                  accepted.providerRecipeID == ticket.targetProfile.providerRecipeID,
                  accepted.qualityProfileID == ticket.targetProfile.qualityProfileID else {
                throw DerivationStoreError.invalid("upgrade replacement has not been accepted")
            }
        }
        let queue = ProviderUpgradeStore(checkpoints: try await factCheckpoints(handle))
        try await queue.finish(id: ticket.id, state: state, now: now)
    }
}
