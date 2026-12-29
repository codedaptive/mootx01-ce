// The census of one duty's debt: `countDutyDebt`, the count `dutyDebt`
// (DutyCensus.swift) takes when something that can change it was written.

import Foundation

extension GeniusLocusKit {
    func countDutyDebt(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> Int? {
        let openGeneration = derivedRebuildGenerations[handle]
        let estate = try estate(for: handle)
        switch kind {
        case .spanEncode:
            let provisioned = (try? await provisionedEmbeddingProvider(for: handle)) == Self.encoderProviderID
            guard provisioned, vectorStores[handle] != nil else { return 0 }
            // The duty pays drawers, then facts owed their two vectors, then
            // retired facts still holding vectors (GeniusLocusKit+reclaimRetiredFactVectors.swift),
            // and one unit when the container centroids are owed a fold.
            let spanDebt = try await DutyBatchStep.debtCount(kind).run {
                try await estate.countSpanIndexDebt()
                    + estate.countFactVectorDebt()
                    + estate.countRetiredFactVectorHolders()
            }
            var centroidDebt = false
            if spanRerankSources[handle] != nil {
                centroidDebt = try await DutyBatchStep.centroidDebt.run { try await containerCentroidsOwed(handle) }
            }
            return spanDebt + (centroidDebt ? 1 : 0)
        case .subjectBackfill:
            // The sweep's own debt: the producer's regeneration tiers, less the
            // drawers it refused. A count over every NULL subject keeps a refused
            // drawer owed for ever, so the drain stops on it.
            guard let producer = subjectProducers[handle] else { return 0 }
            return try await DutyBatchStep.debtCount(kind).run {
                try await estate.countSubjectDebt(includingPipelines: producer.regeneratesPipelines,
                                                  refusedBy: producer.pipelineVersion)
            }
        case .factExtraction:
            guard factExtractors[handle] != nil, try await factExtractionPermitted(for: handle) else { return 0 }
            guard let state = try await factExtractionWorkStatus(handle, now: now, until: { !self.dutyCountGivesWay() })
            else { return nil }
            let upgrades = try await DutyBatchStep.upgradeDebt.run {
                try await providerUpgradeOwedCount(handle, taskID: "fact-extraction")
            }
            return state.runnable + state.inFlight + state.retrying + state.blocked + upgrades
        case .wingLexicon:
            guard let wings = try await DutyBatchStep.wingLexiconDebt.run({ try await wingLexiconOwedWings(handle, now: now) })
            else { return nil }
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            retainOwedScopes(kind, wings.map(\.wing), in: handle)
            retainWingLexiconHolds(Dictionary(wings.map { ($0.wing, $0.revision) }, uniquingKeysWith: { first, _ in first }), in: handle)
            return wings.count
        case .latticeScore:
            guard let ordinary = try await DutyBatchStep.latticeDebt.run({
                try await latticeScoreOwedCount(handle, until: { !self.dutyCountGivesWay() })
            }) else { return nil }
            let upgrades = try await DutyBatchStep.latticeUpgradeDebt.run {
                try await providerUpgradeOwedCount(handle, taskID: "lattice-score")
            }
            return ordinary + upgrades
        case .roomTopics:
            guard let rooms = try await DutyBatchStep.roomTopicDebt.run({ try await roomTopicsOwedRooms(handle) })
            else { return nil }
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            retainOwedScopes(kind, rooms, in: handle)
            return rooms.count
        case .anomalySweep:
            return try await anomalySweepOwedContainers(handle, now: now)?.count
        case .chestRebin:
            guard let rooms = try await chestRebinOwedRooms(handle) else { return nil }
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            retainOwedScopes(kind, rooms.map { Self.chestRebinScope(wing: $0.wing, room: $0.room) }, in: handle)
            return rooms.count
        case .retrainBasis:
            return try await DutyBatchStep.retrainDebt.run {
                let basisOwed = try await basisRetrainOwed(for: handle)
                let providerOwed = try await providerTrainOwed(for: handle)
                return basisOwed || providerOwed
            } ? 1 : 0
        case .factsBackfill:
            return factsBackfillDebt(handle)
        case .rootRebuild:
            return try await DutyBatchStep.rootRebuildDebt.run { try await rootRebuildMetaPending(estate) } ? 1 : 0
        }
    }
}
