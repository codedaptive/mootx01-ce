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
    // MARK: - withdraw

    /// Withdraw a drawer in the estate addressed by `handle` — move its
    /// `State` axis to `.withdrawn`. The substrate writes a
    /// bitmap-audit row atomically with the UPDATE.
    ///
    /// - Parameter now: the caller's instant (SPEC I-8). The audit row and
    ///   the derived-source fold carry it.
    func withdraw(_ handle: EstateHandle, _ frame: WithdrawFrame, now: Date) async throws {
        try requireMounted(handle, verb: "withdraw")
        let estate = try estate(for: handle)
        let previous = try await estate.drawerById(rowID: frame.rowID)
        let current: Drawer?
        do {
            try await estate.withdraw(rowID: frame.rowID, reason: frame.reason, now: now)
            current = try await estate.drawerById(rowID: frame.rowID)
        } catch {
            throw remap(verb: "withdraw", estateID: handle.estateUUID.uuidString, error: error)
        }
        try await foldDerivedSourceMutation(handle, previous: previous, current: current, now: now)
    }
}
