import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    func commitLatticeScoreItem(_ item: LatticeScoreItem, for handle: EstateHandle,
                                catalog: LatticeLabelCatalog, policy: LatticeScorePolicy,
                                executionRequest: LocalExecutionRequest, now: Int64) async throws -> LatticeScoreItem.Outcome {
        let score = item.score
        if let held = try await latticeScoreHold(item, for: handle, executionRequest: executionRequest, now: now) { return held }
        let outcome = LatticeSuggestionAdapter.outcome(disposition: score.disposition,
            acceptedScore: Self.validLatticeScore(score, catalog: catalog, policy: policy))
        let complete = outcome == .completeWithResults
        let coverage = DerivationCoverage(requestedShapeIDs: [LatticeSuggestionAdapter.shapeID],
            coveredRangesByShape: complete ? [LatticeSuggestionAdapter.shapeID: [
                .init(start: 0, end: item.source.content.utf8.count)]] : [:], complete: complete,
            reason: complete ? nil : score.disposition.rawValue)
        let bytes = complete ? try DerivationIdentity.canonicalData(score) : Data()
        let ref = DerivationArtifactRef(artifactID: LatticeSuggestionAdapter.artifactID,
            kind: LatticeSuggestionAdapter.artifactKind, digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
        let result = try DerivationResult(workKey: item.work, producerDeviceID: item.localDeviceID,
            packageID: score.packageID, providerRecipeID: score.providerRecipeID,
            qualityProfileID: score.policyProfileID, outcome: outcome, coverage: coverage,
            artifactRefs: complete ? [ref] : [], createdAt: now)
        let storage = try openStorage(handle)
        try await DerivationStore(storage: storage).stage(result)
        guard complete else {
            if let upgrade = item.upgrade { try await finishProviderUpgrade(upgrade, for: handle, state: .rejected, now: now) }
            return outcome == .filteredNegative || outcome == .unsupported ? .negative : .deferred
        }
        guard let disposition = try await writeLatticeScoreResult(result, bytes: bytes, item: item, storage: storage,
            estateID: handle.estateUUID.uuidString.lowercased(), catalog: catalog, policy: policy) else { return .deferred }
        if let upgrade = item.upgrade {
            try await finishProviderUpgrade(upgrade, for: handle, state: disposition == .accepted ? .accepted : .rejected, now: now)
        }
        return disposition == .accepted ? .scored : .deferred
    }

    private func latticeScoreHold(_ item: LatticeScoreItem, for handle: EstateHandle,
                                  executionRequest: LocalExecutionRequest, now: Int64) async throws -> LatticeScoreItem.Outcome? {
        guard try await featurePreference(taskID: LatticeSuggestionAdapter.taskID, for: handle).enabled else { return .deferred }
        if let current = try await preferredWorkerContext(for: handle, taskID: LatticeSuggestionAdapter.taskID) {
            let decision = try await current.status(work: item.work, shapeIDs: [LatticeSuggestionAdapter.shapeID],
                firstOwedAt: item.firstOwedAt, now: now, executionRequest: executionRequest)
            guard decision.execution == .local else {
                return decision.execution == .waitingResource ? .waitingResource(reason: decision.reason) : .deferred
            }
        }
        if let upgrade = item.upgrade, try await providerUpgradeContext(upgrade, for: handle) == nil { return .deferred }
        return nil
    }

    private func writeLatticeScoreResult(_ result: DerivationResult, bytes: Data, item: LatticeScoreItem,
                                         storage: any Storage, estateID: String, catalog: LatticeLabelCatalog,
                                         policy: LatticeScorePolicy) async throws -> DerivationDisposition? {
        let derivations = DerivationStore(storage: storage)
        try await derivations.stagePart(.init(resultID: result.resultID,
            artifactID: LatticeSuggestionAdapter.artifactID, partIndex: 0, bytes: bytes))
        let prepared = try await derivations.prepare(resultID: result.resultID,
            source: DerivationSourceSnapshot(revision: item.revision, text: item.source.content),
            policy: Self.derivationPolicy(policy),
            validateArtifacts: { result, artifacts, source in
                Self.validArtifact(result, artifacts: artifacts, source: source, catalog: catalog, policy: policy)
            })
        guard prepared.disposition == .ready, let acceptance = prepared.prepared else { return nil }
        return try await storage.transaction(isolation: .serializable) { transaction in
            let rows = transaction.rowStore
            guard let row = try await rows.query(table: "drawers",
                where: .eq(Column(table: "drawers", name: "id"), .text(item.source.id)), // id-binding: stored-row key
                orderBy: [], limit: 1, offset: nil).first,
                  let current = LatticeSuggestionAdapter.sourceSnapshot(
                    estateID: estateID, sourceID: item.source.id, row: row) else {
                return DerivationDisposition.stale
            }
            if let replacing = item.replacing {
                return try await DerivationStore.commitReplacingInvalid(acceptance,
                    currentSource: current, rowStore: rows, invalidResultID: replacing)
            }
            return try await DerivationStore.commit(acceptance, currentSource: current, rowStore: rows)
        }
    }
}
