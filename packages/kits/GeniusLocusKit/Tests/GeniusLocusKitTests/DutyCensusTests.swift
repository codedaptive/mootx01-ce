// DutyCensusTests.swift
//
// The incremental duty census (DutyCensus.swift): a count is taken once and
// answered from the cache until a write that can change it lands; a
// structural write (a capture) dirties every duty, a flag-only write (a
// subject line) dirties only the duty it feeds, and a duty's own batch
// dirties that duty. Pinned through the census state, so the test fails if
// the fold stops classifying verbs or a runner stops marking its duty.

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("Duty census: counts are taken when the estate changes, not every tick")
struct DutyCensusTests {
    private static let room = "duty-census"

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "duty-census-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Duty Census Test Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: params,
                                             embeddingModels: [.deterministic], now: fixedReferenceTime)
        try await kit.permitFactExtractionForTesting(for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle)
    }

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: Self.room, latticeAnchor: LatticeAnchor.udc("000"),
                     addedBy: "duty-census-tests", embeddingModelID: "minilm-v6")
    }

    @Test("a capture dirties every duty, a subject line only the subject backfill, a batch its own duty")
    func censusFoldsVerbsAndBatches() async throws {
        let (kit, handle) = try await openEstate()
        let estate = try await kit.estate(for: handle)
        let t0 = Date(timeIntervalSince1970: 1_800_000_000)

        // First census: a full count, then clean.
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: t0) == 0)
        var census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(!census.dirty.contains(.chestRebin))
        #expect(census.counts[.chestRebin] == 0)

        // A capture is a structural write: every duty is dirty again and
        // the chest re-bin count is taken fresh.
        let drawers = try await estate.captureBatch((0..<500).map {
            frame("Project Falcon status note \($0): the deploy target is the staging cluster.")
        }, now: t0)
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: t0.addingTimeInterval(1)) == 1)
        census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(!census.dirty.contains(.chestRebin))
        #expect(census.dirty.contains(.anomalySweep), "the capture dirtied the other duties too")

        // Take the other count too (the provisioned estate's charter rooms
        // owe a first scoring) so the next fold shows only what the subject
        // line touches.
        _ = try await kit.dutyDebt(.anomalySweep, in: handle, now: t0.addingTimeInterval(1))
        census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(census.dirty.isDisjoint(with: [.chestRebin, .anomalySweep]))

        // A subject line is a flag-only write: the subject backfill is
        // dirty, the chest re-bin is not, and its count answers from the
        // cache.
        _ = try await estate.setSubjectRepresentation(
            drawerId: drawers[0].id, subject: "Falcon deploy target", pipelineVersion: "test-v1",
            at: t0.addingTimeInterval(2))
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: t0.addingTimeInterval(3)) == 1)
        census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(census.dirty.contains(.subjectBackfill))
        #expect(!census.dirty.contains(.chestRebin))

        #expect(try await kit.runChestRebinBatch(handle, limit: 1, now: t0.addingTimeInterval(4)) == 1)
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: t0.addingTimeInterval(5)) == 0)
    }

    /// An extractor that finds nothing, under recipe version `version`.
    private struct RecipeExtractor: FactExtractor {
        let version: String
        var spec: FactExtractorModelSpec {
            FactExtractorModelSpec(providerID: "census", modelID: "recipe", modelVersion: version, schemaVersion: "census-v1",
                                   extractorKind: .specializedModel, maximumInputCharacters: 10_000, maximumFactsPerSource: 16)
        }
        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                                   modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
    }

    /// Switching the fact extractor's recipe clears bit 28 on every source, a
    /// write the audit log does not carry; the census must count the
    /// fact-extraction debt fresh after it, or the duty never queues the
    /// re-extraction. Rust twin:
    /// `a_fact_extractor_recipe_switch_dirties_the_fact_extraction_census`.
    @Test("a fact extractor recipe switch dirties the fact-extraction census")
    func recipeSwitchDirtiesTheFactExtractionCensus() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "duty-census-tests")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let t0 = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: t0)
        try await kit.permitFactExtractionForTesting(for: handle, now: t0)
        _ = try await kit.capture(handle, frame("Maya lives in Lisbon."), now: t0)
        _ = try await kit.activateFactExtractor(RecipeExtractor(version: "1"), recipeID: "census-recipe", for: handle)
        #expect(try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: t0).unitsPaid == 1)
        #expect(try await kit.dutyDebt(.factExtraction, in: handle, now: t0.addingTimeInterval(1)) == 0)
        var census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(!census.dirty.contains(.factExtraction), "the settled count is cached")

        #expect(try await kit.activateFactExtractor(RecipeExtractor(version: "2"), recipeID: "census-recipe", for: handle) == 1)
        census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(census.dirty.contains(.factExtraction))
        #expect(try await kit.dutyDebt(.factExtraction, in: handle, now: t0.addingTimeInterval(2)) == 1)
        #expect(try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: t0.addingTimeInterval(2)).unitsPaid == 1,
                "the switched recipe re-extracts the source")
        try await kit.close(handle)
    }

    @Test("verb classification: flag-only verbs name their duty, everything else names all")
    func verbClassification() {
        #expect(DutyCensus.dutiesTouched(by: "setSubject") == [.subjectBackfill])
        #expect(DutyCensus.dutiesTouched(by: "subjectRefused") == [.subjectBackfill])
        #expect(DutyCensus.dutiesTouched(by: LocusKit.DrawerStore.encodeCompleteVerb).isEmpty)
        #expect(DutyCensus.dutiesTouched(by: "reindexComplete").isEmpty)
        #expect(DutyCensus.dutiesTouched(by: "capture") == Set(DutyKind.allCases))
        #expect(DutyCensus.dutiesTouched(by: LocusKit.Estate.chestRebinVerb) == Set(DutyKind.allCases))
    }
}
