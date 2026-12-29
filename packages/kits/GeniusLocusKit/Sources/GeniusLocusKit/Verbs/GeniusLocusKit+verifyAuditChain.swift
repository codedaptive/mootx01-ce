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
    // MARK: - verifyAuditChain

    /// Verify the integrity of the unified audit log for the estate
    /// addressed by `handle`.
    ///
    /// Pulls the latest audit rows from the estate's LocusKit tier
    /// (`feedAuditLog`) so the check runs against current history, then
    /// runs `AuditChainVerifier` over the merged log. Returns an
    /// `AuditChainReport` per NEURONKIT_SPEC § 9 C-4 / invariant C-12:
    /// `valid == false` with `firstBrokenAt` set on the first broken
    /// entry, `valid == true` and `firstBrokenAt == nil` on a clean
    /// chain (including an empty one).
    ///
    /// The C-4 monitor may also emit an `AuditIntegrityProposal` on a break.
    /// That side effect belongs to the NeuronKit layer that wraps this verb.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is
    ///   stale; any LocusKit failure surfaced while feeding the log.
    func verifyAuditChain(_ handle: EstateHandle) async throws -> AuditChainReport {
        // Resolve the handle up front so a stale handle raises
        // estateNotOpen before any storage work, matching the other verbs.
        _ = try estate(for: handle)
        // auditLog(for:) reads the _storagekit_audit table with one bounded SQL query.
        let log = try await auditLog(for: handle)
        return AuditChainVerifier.verify(log)
    }
}
