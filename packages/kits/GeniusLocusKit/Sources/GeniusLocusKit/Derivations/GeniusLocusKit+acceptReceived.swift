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
    /// The receiver acceptance. When the work key's acceptance pointer names
    /// a result that is gone and `restoresSurvivors` is set, the best
    /// surviving result is restored (`restoreBestSurvivor`) once the arriving
    /// result has passed its own validation and before its commit, so it is
    /// ranked against that survivor rather than replacing a pointer to
    /// nothing, and a result that never validates costs no restore.
    internal func acceptReceived(_ handle: EstateHandle, resultID: String, policies: DerivationReceiverPolicies, now: Date,
                                restoresSurvivors: Bool) async throws -> DerivationDisposition {
        #if DEBUG
        try receiverAcceptanceFault?(resultID)
        #endif
        try requireMounted(handle, verb: "acceptTransferredDerivation")
        let storage = try openStorage(handle)
        let derivations = DerivationStore(storage: storage)
        let result: DerivationResult
        do {
            guard let received = try await derivations.result(id: resultID) else { return decided(handle, .init(.result, .waiting)) }
            result = received
        } catch is DecodingError { return decided(handle, .init(.result, .invalid)) }
          catch DerivationStoreError.invalid { return decided(handle, .init(.result, .invalid)) }
        guard Set(result.artifactRefs.map(\.artifactID)).count == result.artifactRefs.count else {
            return decided(handle, .init(.result, .invalid, reason: "duplicate artifact"))
        }
        guard result.workKey.sourceRevision.estateID == handle.estateUUID.uuidString.lowercased(),
              var policy = policies.policy(for: result) else { return decided(handle, .init(.policy, .refused)) }
        if result.workKey.taskID == FactDerivationAdapter.taskID {
            // The receiver breaks equal-rank fact ties as the drain does: by this
            // device's active fact-extractor recipe, read from LocusKit's registry
            // (a mounted estate always carries its table; no active row, no tier).
            policy = policy.withActiveProviderRecipe(try await FactExtractorModelStore(storage: storage).active()?.recipeID)
        }
        let sourceID = result.workKey.sourceRevision.sourceID
        let sourceRows = try await storage.rowStore.query(table: "drawers",
            where: .idEq(Column(table: "drawers", name: "id"), sourceID),
            orderBy: [], limit: 1, offset: nil)
        guard let sourceRow = sourceRows.first else { return decided(handle, .init(.source, .waiting)) }
        guard let snapshot = Self.receiverSnapshot(result: result, sourceID: sourceID, row: sourceRow) else {
            return decided(handle, .init(.source, .invalid))
        }
        guard snapshot.eligible else { return decided(handle, .init(.eligibility, .refused)) }
        guard snapshot.authorized else { return decided(handle, .init(.authorization, .refused)) }
        guard snapshot.revision == result.workKey.sourceRevision else { return decided(handle, .init(.sourceRevision, .stale)) }
        if let accepted = try await derivations.accepted(workKey: result.workKey),
           accepted.resultID == result.resultID { return decided(handle, .init(.alreadyAccepted, .retained)) }
        let latticeProfile = policies.lattice.first {
            $0.policy.catalogID == result.workKey.catalogID &&
            $0.policy.policyRevision == result.workKey.targetPolicyRevision &&
            $0.policy.qualityRanks[result.qualityProfileID] != nil
        }
        let preparation = try await derivations.prepare(resultID: resultID, source: snapshot,
            policy: policy, validateArtifacts: { result, artifacts, source in
                Self.validateReceivedArtifact(result, artifacts: artifacts, source: source,
                    lattice: latticeProfile)
            })
        guard preparation.disposition == .ready, let prepared = preparation.prepared else {
            return decided(handle, .init(.prepare, preparation.disposition, reason: preparation.reason))
        }
        if result.workKey.taskID == "fact-extraction" {
            guard try await Self.validateReceivedFactRows(result, artifacts: prepared.artifacts,
                rowStore: storage.rowStore) else { return decided(handle, .init(.factRows, .waiting)) }
            switch try await Self.validateQualificationProof(result, rows: storage.rowStore, policies: policies,
                                                        sourceUTF8ByteCount: snapshot.text.utf8.count) {
            case .valid: break
            case .waiting: return decided(handle, .init(.qualificationProof, .waiting))
            case .refused: return decided(handle, .init(.qualificationProof, .refused))
            }
        }
        let workKeyDigest = try result.workKey.digest()
        if restoresSurvivors, try await derivations.acceptanceIsDangling(workKeyDigest: workKeyDigest) {
            _ = try await restoreBestSurvivor(handle, storage: storage, workKeyDigest: workKeyDigest,
                                              excluding: resultID, policies: policies, now: now)
        }
        guard result.workKey.taskID == "fact-extraction" else {
            return decided(handle, try await storage.transaction(isolation: .serializable) { transaction in
                let rows = transaction.rowStore
                guard let current = try await rows.query(table: "drawers",
                    where: .idEq(Column(table: "drawers", name: "id"), sourceID),
                    orderBy: [], limit: 1, offset: nil).first,
                      let rechecked = Self.receiverSnapshot(result: result, sourceID: sourceID, row: current) else {
                    return ReceiverAcceptanceDecision(.sourceRecheck, .stale)
                }
                return ReceiverAcceptanceDecision(.commit,
                    try await DerivationStore.commit(prepared, currentSource: rechecked, rowStore: rows))
            })
        }
        // A fact result commits through LocusKit, which refreshes in place every
        // stored row the result names whose marker or binding names another result
        // (CONVERGENCEKIT_SPEC I-14: a refresh syncs as a new audited version;
        // the peer's in-place refresh itself never arrives, since `kg_facts`,
        // bindings and canonical values sync append-only).
        let received = try Self.receivedFacts(prepared.artifacts)
        var canonicalValues: [String: KGFactCanonicalValue] = [:]
        for fact in received.facts {
            if let value = received.canonical[fact.id] {
                canonicalValues[fact.id] = try FactDerivationAdapter.storedCanonicalValue(value, assertionKind: fact.assertionKind)
            }
        }
        guard let contentKind = Int(result.workKey.sourceRevision.contextRevision.dropFirst("content-kind:".count)),
              result.workKey.sourceRevision.contextRevision.hasPrefix("content-kind:") else {
            return decided(handle, .init(.contentKind, .invalid))
        }
        let context = FactDerivationPublicationContext(resultID: result.resultID,
            workKeyDigest: workKeyDigest, sourceRevisionDigest: try result.workKey.sourceRevision.digest(),
            expectedContentKind: contentKind, canonicalValues: canonicalValues)
        let disposition = ReceiverDispositionBox()
        let store = try await ensureKGStore(for: handle, now: now)
        do {
            let refreshed = try await store.refreshTransferredFacts(sourceID: sourceID, facts: received.facts,
                // This device's time stamps the HLC of a refresh's audit event; a
                // peer's `createdAt` never moves this device's clock.
                context: context, now: now,
                acceptDerivation: { rows, _ in
                    guard let current = try await rows.query(table: "drawers",
                        where: .idEq(Column(table: "drawers", name: "id"), sourceID),
                        orderBy: [], limit: 1, offset: nil).first,
                          let rechecked = Self.receiverSnapshot(result: result, sourceID: sourceID, row: current) else {
                        disposition.set(.init(.sourceRecheck, .stale)); return .retainExisting
                    }
                    guard try await Self.validateReceivedFactRows(result, artifacts: prepared.artifacts, rowStore: rows) else {
                        disposition.set(.init(.factRows, .waiting, reason: "in transaction")); return .retainExisting
                    }
                    let committed = try await DerivationStore.commit(prepared, currentSource: rechecked, rowStore: rows)
                    disposition.set(.init(.commit, committed))
                    return committed == .accepted ? .publish : .retainExisting
                })
            // LocusKit answers nil when it finds no source row in its own transaction.
            return decided(handle, refreshed == nil ? .init(.sourceRecheck, .stale, reason: "no source row in the refresh")
                                                    : disposition.value)
        } catch LocusKitError.invalidContent(let text) where text.hasPrefix(DrawerStore.factRefreshGateRefusal + ": ") {
            // LocusKit's audit gate refused the refresh and rolled it back: that is a
            // refused row, which the pass counts before moving to the next one.
            return decided(handle, .init(.refreshGate, .refused))
        }
    }
}
