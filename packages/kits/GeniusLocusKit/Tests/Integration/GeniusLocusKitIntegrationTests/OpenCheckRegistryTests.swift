import FactExtractionKit
import Foundation
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

@Suite("Registry open checks in the close window")
struct OpenCheckRegistryTests {
    @Test("applying active lattice scores refuses the close window")
    func applyActiveLatticeScoresRefusesStaleHandle() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = LatticeApplyRequest(resultID: "result", sourceID: "source", expectedSourceRevisionDigest: "digest")
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.applyActiveLatticeScores(handle, requests: [request], actorID: "actor",
                                                          now: Date(timeIntervalSince1970: 1_700_000_000))
            }
        }
        try await kit.close(handle)
    }

    @Test("reviewing active lattice scores refuses the close window")
    func reviewActiveLatticeScoresRefusesStaleHandle() async throws {
        let (kit, handle) = try await openBareEstate()
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.reviewActiveLatticeScores(handle, sourceIDs: ["source"])
            }
        }
        try await kit.close(handle)
    }

    @Test("applying active lattice scores rejects a blank actor")
    func applyActiveLatticeScoresRejectsBlankActor() async throws {
        let (kit, handle) = try await openBareEstate()
        let catalog = LatticeLabelCatalog(catalogID: "fixture", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [])
        let policy = LatticeScorePolicy(catalogID: "fixture", policyRevision: "1",
            qualityRanks: ["fixture": 1], minimumScoreByProfile: ["fixture": 0.5])
        try await kit.activateLatticeScorer(.init(scorer: CloseWindowScorer(), catalog: catalog, policy: policy), for: handle)
        await #expect(throws: LatticeScoreError.invalidPolicy) {
            _ = try await kit.applyActiveLatticeScores(handle, requests: [], actorID: "  ",
                                                      now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        try await kit.close(handle)
    }

    @Test("auditLog refuses an estate removed from the registry")
    func auditLog() async throws {
        let (kit, handle) = try await openBareEstate()
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.auditLog(for: handle)
            }
        }
        try await kit.close(handle)
    }

    @Test("fingerprint writes refuse an estate removed from the registry")
    func writeStructuralFingerprints() async throws {
        let (kit, handle) = try await openBareEstate()
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.writeStructuralFingerprints(
                    handle: handle, drawers: [(id: "drawer", content: "A test sentence.")],
                    now: Date(timeIntervalSince1970: 1_700_000_000))
            }
        }
        try await kit.close(handle)
    }

    @Test("rewinding acceptance refuses a handle removed from the registry")
    func closeWindowNewRewindDerivationAcceptance() async throws {
        let (kit, handle) = try await openBareEstate()
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.rewindDerivationAcceptance(handle)
            }
        }
        try await kit.close(handle)
    }

    @Test("scorer activation refuses a handle removed from the registry")
    func closeWindowNewActivateLatticeScorer() async throws {
        let (kit, handle) = try await openBareEstate()
        let catalog = LatticeLabelCatalog(catalogID: "fixture", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [])
        let policy = LatticeScorePolicy(catalogID: "fixture", policyRevision: "1",
            qualityRanks: ["fixture": 1], minimumScoreByProfile: ["fixture": 0.5])
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                try await kit.activateLatticeScorer(.init(scorer: CloseWindowScorer(), catalog: catalog, policy: policy),
                                                    for: handle)
            }
            #expect(await kit.latticeScorers[handle] == nil)
        }
        try await kit.close(handle)
    }

    @Test("encoder activation does not log a handle removed from the registry", .scratchDirectory)
    func closeWindowNewActivateSpanEncoder() async throws {
        let (kit, handle) = try await openRetrainEstate(
            TestScratch.directory, owed: true, now: Date(timeIntervalSince1970: 1_700_000_000))
        let storage = try #require(await kit.storages[handle])
        let models = EncoderModelStore(storage: storage)
        try await models.upsert(GeniusLocusKit.defaultEncoderModelRow(isActive: false))
        try #require(await kit.encoderLaneOffLogged == [handle])
        await kit.withCloseWindow(handle) {
            await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
            #expect(await !kit.encoderLaneOffLogged.contains(handle))
        }
        try await kit.close(handle)
    }

    @Test("provider registration refuses a handle removed from the registry", .scratchDirectory)
    func closeWindowNewRegisterProvider() async throws {
        let (kit, handle) = try await openRetrainEstate(
            TestScratch.directory, owed: true, now: Date(timeIntervalSince1970: 1_700_000_000))
        let storage = try #require(await kit.storages[handle])
        let workers = PreferredWorkerStore(storage: storage)
        let registration = ProviderRegistration(id: "00000000-0000-4000-8000-000000000002", deviceID: "desktop",
            taskID: "lattice-score", packageID: "fixture", providerRecipeID: "fixture",
            contractVersion: 1, qualityProfileID: "fixture", languageSet: ["en"], shapeIDs: ["fdc.filing"],
            authorizedScopeRef: "scope", resourceClass: .desktop, readiness: .lazyReady, issuedAt: 1_700_000_000_000,
            expiresAt: 1_700_086_400_000, recordRevision: HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 0))
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                try await kit.registerProvider(registration, for: handle, now: 1_700_000_000_000)
            }
            let registrations = try await workers.registrations(taskID: "lattice-score")
            #expect(registrations.isEmpty)
        }
        try await kit.close(handle)
    }

    @Test("extractor activation refuses a handle removed from the registry", .scratchDirectory)
    func closeWindowNewActivateFactExtractor() async throws {
        let (kit, handle) = try await openRetrainEstate(
            TestScratch.directory, owed: true, now: Date(timeIntervalSince1970: 1_700_000_000))
        try #require(await kit.factExtractors[handle] == nil)
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.activateFactExtractor(CloseWindowExtractor(), recipeID: "fixture", for: handle)
            }
            #expect(await kit.factExtractors[handle] == nil)
            #expect(await kit.factExtractorRecipeIDs[handle] == nil)
        }
        try await kit.close(handle)
    }

    @Test("encoder seeding refuses an estate removed from the registry", .scratchDirectory)
    func seedDefaultEncoderModelIfAbsent() async throws {
        let (kit, handle) = try await openRetrainEstate(
            TestScratch.directory, owed: true, now: Date(timeIntervalSince1970: 1_700_000_000))
        let storage = try #require(await kit.storages[handle])
        let models = EncoderModelStore(storage: storage)
        try await models.upsert(GeniusLocusKit.defaultEncoderModelRow(isActive: false))
        try #require(try await models.active() == nil)
        try await kit.withCloseWindow(handle) {
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.seedDefaultEncoderModelIfAbsent(for: handle)
            }
            let active = try await models.active()
            #expect(active == nil)
        }
        try await kit.close(handle)
    }
}
