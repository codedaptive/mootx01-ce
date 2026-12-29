// FactExtractionDutyTests+Discard.swift
// FactExtractionDutyTests: staged results that lose selection and the discard retry (suite declared in FactExtractionDutyTests.swift).

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    /// The failed-discard records waiting for the duty's retry.
    private func undiscardedRecords(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [String] {
        let queue = try #require(await kit.dreamingQueues[handle])
        return try await QueueCheckpointStore(queue: queue).payloads(stream: FactExtractionBatchWork.undiscardedStream)
            .compactMap { String(data: $0, encoding: .utf8) }
    }

    @Test("a publication that loses the selection leaves no staged result")
    func outSelectedPublicationLeavesNoStagedResult() async throws {
        let (kit, handle) = try await openEstate(owner: "out-selected")
        let drawer = try await capture(kit, handle, content: "A friendly hello.")
        let model = spec()
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
        }, recipeID: "out-selected", for: handle)
        let recipeID = try #require(await kit.factExtractorRecipeIDs[handle])
        let storage = try #require(await kit.storages[handle])
        let store = try await DrawerStore(storage: storage, now: now), derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let strong = QualifiedWorkerProfile(taskID: FactDerivationAdapter.taskID, language: "en", shapeIDs: [FactDerivationAdapter.shapeID],
            packageID: "\(model.modelID)@\(model.modelVersion)", providerRecipeID: recipeID, contractVersion: 1,
            qualityProfileID: "strong", rank: 5)
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: drawer, recipeID: recipeID, spec: model,
            facts: [], store: store, derivations: derivations, now: now, qualifiedProfile: strong) == 0)
        #expect(try await unacceptedFactResults(kit, handle, sourceID: drawer.id) == 0)
        // A lower-ranked publication of the same work loses the selection.
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: drawer, recipeID: recipeID, spec: model,
            facts: [], store: store, derivations: derivations, now: now.addingTimeInterval(1)) == 0)
        #expect(try await unacceptedFactResults(kit, handle, sourceID: drawer.id) == 0, "the out-selected result is discarded")
        #expect(try await derivations.accepted(workKey: FactDerivationAdapter.workKey(estateID: estateID, source: drawer))?
            .qualityProfileID == "strong")
    }

    @Test("a staged result whose discard failed is removed by the next duty run")
    func failedDiscardIsRetriedOnTheNextRun() async throws {
        let (kit, handle) = try await openEstate(owner: "failed-discard")
        let drawer = try await capture(kit, handle, content: "A friendly hello.")
        let model = spec()
        let empty = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
        }
        _ = try await kit.activateFactExtractor(empty, recipeID: "strong-recipe", for: handle)
        let recipeID = try #require(await kit.factExtractorRecipeIDs[handle])
        let storage = try #require(await kit.storages[handle])
        let store = try await DrawerStore(storage: storage, now: now), derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let strong = QualifiedWorkerProfile(taskID: FactDerivationAdapter.taskID, language: "en", shapeIDs: [FactDerivationAdapter.shapeID],
            packageID: "\(model.modelID)@\(model.modelVersion)", providerRecipeID: recipeID, contractVersion: 1,
            qualityProfileID: "strong", rank: 5)
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: drawer, recipeID: recipeID, spec: model,
            facts: [], store: store, derivations: derivations, now: now, qualifiedProfile: strong) == 0)
        // A new recipe re-owes the source; the duty's rank-1 publication of the
        // same work loses the selection, and its discard fails.
        _ = try await kit.activateFactExtractor(empty, recipeID: "weak-recipe", for: handle)
        let work = try #require(try await kit.prepareFactExtractionBatch(handle, limit: 1, now: now.addingTimeInterval(1)))
        await work.derivations.setDiscardFault { _ in throw DiscardFault() }
        _ = try await work.run()
        #expect(try await unacceptedFactResults(kit, handle, sourceID: drawer.id) == 1, "the failed discard left the row")
        #expect(try await undiscardedRecords(kit, handle).count == 1)
        let attempts = try await attemptRecords(kit, handle, sourceID: drawer.id).map(\.resultID)
        #expect(!attempts.isEmpty)
        _ = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(2))
        #expect(try await unacceptedFactResults(kit, handle, sourceID: drawer.id) == 0, "the next run's retry removed it")
        #expect(try await undiscardedRecords(kit, handle).isEmpty)
        #expect(Set(try await attemptRecords(kit, handle, sourceID: drawer.id).map(\.resultID)).isSuperset(of: attempts),
            "the retry never touches an attempt record")
        #expect(try await derivations.accepted(workKey: FactDerivationAdapter.workKey(estateID: estateID, source: drawer))?
            .qualityProfileID == "strong")
    }

    @Test("the discard retry keeps an accepted result and its record goes")
    func discardRetryKeepsTheAcceptedResult() async throws {
        let (kit, handle) = try await openEstate(owner: "failed-discard-accepted")
        let drawer = try await capture(kit, handle, content: "A friendly hello.")
        let model = spec()
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
        }, recipeID: "accepted-recipe", for: handle)
        let work = try #require(try await kit.prepareFactExtractionBatch(handle, limit: 1, now: now))
        await work.derivations.setDiscardFault { _ in throw DiscardFault() }
        _ = try await work.run()
        let estateID = handle.estateUUID.uuidString.lowercased()
        let derivations = DerivationStore(storage: try #require(await kit.storages[handle]))
        let accepted = try #require(try await derivations.accepted(workKey: FactDerivationAdapter.workKey(estateID: estateID, source: drawer)))
        #expect(try await undiscardedRecords(kit, handle) == [accepted.resultID], "the failed discard of the accepted result was recorded")
        let before = Set(try await factResults(kit, handle, sourceID: drawer.id).map(\.resultID))
        _ = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(try await undiscardedRecords(kit, handle).isEmpty)
        #expect(try await derivations.accepted(workKey: FactDerivationAdapter.workKey(estateID: estateID, source: drawer))?
            .resultID == accepted.resultID, "an accepted result is never touched")
        #expect(Set(try await factResults(kit, handle, sourceID: drawer.id).map(\.resultID)).isSuperset(of: before))
    }
}

/// The failure the discard test seam injects.
private struct DiscardFault: Error {}
