import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Re-ranks the surviving results of a work key whose accepted result is
    /// gone. The candidates are `DerivationStore.restoreCandidates`: the
    /// results this device's acceptance ranked, best stored rank first, then
    /// the publications it never ranked. Each one goes through the whole receiver
    /// acceptance again (source, policy, parts, artifact and fact rows), so a
    /// stored rank only orders the candidates and never admits one, and
    /// `commit`'s order (rank, then completion, then this device's active
    /// fact-extractor recipe, then partial coverage, then the lower result ID;
    /// a same-content replay of the active recipe is retained) picks the best
    /// of those that still validate. A
    /// candidate whose acceptance throws is passed over like one that does
    /// not validate, so one broken survivor never blocks the others, the
    /// arriving result or the pointer scan; only cancellation propagates.
    /// Returns whether the work key accepts a result again.
    internal func restoreBestSurvivor(_ handle: EstateHandle, storage: any Storage, workKeyDigest: String,
                                     excluding: String?, policies: DerivationReceiverPolicies, now: Date) async throws -> Bool {
        let derivations = DerivationStore(storage: storage)
        for candidate in try await derivations.restoreCandidates(workKeyDigest: workKeyDigest, limit: Self.survivorLimit)
            where candidate != excluding {
            do { _ = try await acceptReceived(handle, resultID: candidate, policies: policies, now: now, restoresSurvivors: false) }
            catch is CancellationError { throw CancellationError() }
            catch { continue }
        }
        return try await !derivations.acceptanceIsDangling(workKeyDigest: workKeyDigest)
    }

    /// Survivors re-ranked per work key: the results of one work key are a
    /// handful of attempts, so 64 bounds a pathological history without
    /// cutting a real one.
    private static var survivorLimit: Int { 64 }

    /// Accepts one transferred result under `policies`, restoring the best
    /// survivor first when its work key's pointer dangles. `now` is this
    /// device's time; it stamps the audit event of a fact refresh the
    /// acceptance applies. A quiesced or draining estate throws
    /// `GeniusLocusKitError.estateQuiesced`; then a stale handle (closed, or
    /// never opened) throws `GeniusLocusKitError.estateNotOpen`.
    func acceptTransferredDerivation(_ handle: EstateHandle, resultID: String,
                                     policies: DerivationReceiverPolicies, now: Date) async throws -> DerivationDisposition {
        try await acceptReceived(handle, resultID: resultID, policies: policies, now: now, restoresSurvivors: true)
    }

    /// Returns `decision`'s disposition, first keeping it as the estate's last
    /// receiver decision in debug builds (`receiverAcceptanceDecision(for:)`).
    internal func decided(_ handle: EstateHandle, _ decision: ReceiverAcceptanceDecision) -> DerivationDisposition {
        #if DEBUG
        receiverAcceptanceDecisions[handle] = decision
        #endif
        return decision.disposition
    }
}
