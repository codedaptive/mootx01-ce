// FactSourceLifecycleContractTests.swift
// Fact source lifecycle contracts: superseded sources, recipe identity and the debt census.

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

private actor ContractCalls {
    private(set) var count = 0
    func record() { count += 1 }
}

@Suite("Fact source lifecycle contracts", .serialized)
struct FactSourceLifecycleContractTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let model = FactExtractorModelSpec(providerID: "contract", modelID: "fixture",
        modelVersion: "1", schemaVersion: "v1", extractorKind: .specializedModel,
        maximumInputCharacters: 4096, maximumFactsPerSource: 8)

    private func open() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "step4-contract")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ text: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "contracts",
            latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test", eventTime: now), now: now)
    }

    private func extractor() -> ClosureFactExtractor {
        let model = model
        return ClosureFactExtractor(spec: model) { request in
            let candidates: [FactCandidate]
            if request.sourceText == "Hello." {
                candidates = []
            } else if request.sourceText == "Bad output fixture." {
                candidates = [.init(subject: "Jack", predicate: "works at", object: "Acme",
                    evidenceQuote: "Not in source.", confidence: 0.5)]
            } else {
                candidates = [.init(subject: "Jack", predicate: "works at", object: "Acme",
                    evidenceQuote: request.sourceText, confidence: 0.5)]
            }
            return .init(sourceDigest: request.sourceDigest, providerID: model.providerID,
                modelID: model.modelID, modelVersion: model.modelVersion,
                schemaVersion: model.schemaVersion, candidates: candidates)
        }
    }

    @Test func schemaVersionChangesWorkflowRecipeIdentity() {
        let changed = FactExtractorModelSpec(providerID: model.providerID, modelID: model.modelID,
            modelVersion: model.modelVersion, schemaVersion: "v2", extractorKind: model.extractorKind,
            maximumInputCharacters: model.maximumInputCharacters, maximumFactsPerSource: model.maximumFactsPerSource)
        let first = GeniusLocusKit.factWorkflowRecipe("base", spec: model)
        #expect(first == GeniusLocusKit.factWorkflowRecipe("base", spec: model))
        #expect(first != GeniusLocusKit.factWorkflowRecipe("base", spec: changed))
    }

    @Test func supersededDuringInferencePublishesFromStateClearedBitmap() async throws {
        let (kit, handle) = try await open()
        let source = try await capture(kit, handle, "Jack works at Acme.")
        let model = model
        let calls = ContractCalls()
        let extractor = ClosureFactExtractor(spec: model) { request in
            await calls.record()
            try await kit.mutate(handle, .init(rowID: source.id, kind: .supersede), now: now)
            return .init(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [.init(subject: "Jack", predicate: "works at", object: "Acme",
                    evidenceQuote: request.sourceText, confidence: 0.5)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "race", for: handle)
        let batch = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(batch.factsFiled == 1 && batch.refusedSources == 0)
        #expect(await calls.count == 1)
        let estate = try await kit.estate(for: handle)
        let after = try #require(try await estate.getDrawers(ids: [source.id]).first)
        #expect(after.state == .superseded)
        let facts = try await estate.kgFacts(sourceDrawerIDEq: source.id)
        #expect(facts.count == 1)
        #expect(facts.allSatisfy { $0.adjectiveBitmap == after.adjectiveBitmap & ~FactDerivationAdapter.stateFieldMask })
    }

    @Test func supersededNonemptySourceOwesDebtAndBatchSettlesIt() async throws {
        let (kit, handle) = try await open()
        let source = try await capture(kit, handle, "Jack works at Acme.")
        try await kit.mutate(handle, .init(rowID: source.id, kind: .supersede), now: now)
        _ = try await kit.activateFactExtractor(extractor(), recipeID: "v1", for: handle)
        #expect(try await kit.factExtractionWorkStatus(handle, now: now).runnable == 1)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 1)
        #expect(try await kit.factExtractionWorkStatus(handle, now: now).runnable == 0)
        #expect(try await kit.estate(for: handle).kgFacts(sourceDrawerIDEq: source.id).count == 1)
    }

    @Test func supersededEmptyAndRejectedSourcesRetainDistinctSettledOutcomes() async throws {
        let (kit, handle) = try await open()
        let empty = try await capture(kit, handle, "Hello.")
        let bad = try await capture(kit, handle, "Bad output fixture.")
        for source in [empty, bad] { try await kit.mutate(handle, .init(rowID: source.id, kind: .supersede), now: now) }
        _ = try await kit.activateFactExtractor(extractor(), recipeID: "v1", for: handle)
        let batch = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(batch.completedSources == 1 && batch.failedSources == 1)
        let interim = try await kit.factExtractionWorkStatus(handle, now: now)
        #expect(interim.completedEmpty == 1 && interim.retrying == 1)
        let later = now.addingTimeInterval(31)
        #expect(try await kit.runFactExtractionBatch(handle, now: later).rejectedSources == 1)
        let status = try await kit.factExtractionWorkStatus(handle, now: later)
        #expect(status.completedEmpty == 1 && status.rejected == 1 && status.runnable == 0)
        #expect(try await kit.estate(for: handle).allKGFacts().isEmpty)
    }

    @Test func supersededDebtReopensOnRecipeChange() async throws {
        let (kit, handle) = try await open()
        let source = try await capture(kit, handle, "Hello.")
        try await kit.mutate(handle, .init(rowID: source.id, kind: .supersede), now: now)
        let worker = extractor()
        _ = try await kit.activateFactExtractor(worker, recipeID: "v1", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).completedSources == 1)
        #expect(try await kit.factExtractionWorkStatus(handle, now: now).runnable == 0)
        _ = try await kit.activateFactExtractor(worker, recipeID: "v2", for: handle)
        #expect(try await kit.factExtractionWorkStatus(handle, now: now).runnable == 1)
    }

    @Test func supersededBatchAndCensusExcludeWithdrawnAndExpungedSources() async throws {
        let (kit, handle) = try await open()
        let live = try await capture(kit, handle, "Jack works at Acme.")
        try await kit.mutate(handle, .init(rowID: live.id, kind: .supersede), now: now)
        let withdrawn = try await capture(kit, handle, "Jack works at Withdrawn.")
        let deleted = try await capture(kit, handle, "Jack works at Deleted.")
        try await kit.withdraw(handle, .init(rowID: withdrawn.id, reason: "test"), now: now)
        _ = try await kit.expunge(handle, .init(rowID: deleted.id, reason: "test", confirmation: true), now: now)
        _ = try await kit.activateFactExtractor(extractor(), recipeID: "v1", for: handle)
        let before = try await kit.factExtractionWorkStatus(handle, now: now)
        let batch = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(batch.completedSources == 1 && batch.factsFiled == 1)
        let after = try await kit.factExtractionWorkStatus(handle, now: now)
        for (status, runnable) in [(before, 1), (after, 0)] {
            #expect(status.runnable == runnable)
            #expect(status.waitingResource == 0 && status.deferred == 0 && status.disabled == 0
                && status.inFlight == 0)
            #expect(status.partial == 0 && status.retrying == 0 && status.blocked == 0
                && status.rejected == 0)
            #expect(status.notApplicable == 0 && status.completedEmpty == 0 && status.upgradesOwed == 0)
        }
        let facts = try await kit.estate(for: handle).allKGFacts()
        #expect(facts.count == 1 && facts.first?.sourceDrawerID == live.id)
    }

}
