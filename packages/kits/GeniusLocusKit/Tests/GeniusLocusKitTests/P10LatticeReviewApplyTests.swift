import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

private struct ScriptedFilingScorer: LatticeScorer {
    let packageID = "shared-classifier-package"
    let providerRecipeID = "filing-recipe-v1"
    let policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        LatticeScoreResult.validate(request: request, packageID: packageID,
            providerRecipeID: providerRecipeID, policyProfileID: policyProfileID,
            scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}

@Suite("P10 explicit FDC review/apply", .serialized)
struct P10LatticeReviewApplyTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    func fixture() async throws -> (GeniusLocusKit, EstateHandle, LatticeLabelCatalog, LatticeScorePolicy) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p10-filing-owner")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        let catalog = LatticeLabelCatalog(catalogID: "p10-test-fdc-catalog",
            latticeDigest: String(repeating: "a", count: 64), language: "en", depth: 1,
            labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: ["qualified-filing-en-v1": 1],
            minimumScoreByProfile: ["qualified-filing-en-v1": 0.85])
        return (kit, handle, catalog, policy)
    }

    @Test func reviewDoesNotMutateAndExplicitApplyAuditsActor() async throws {
        let (kit, handle, catalog, policy) = try await fixture()
        let source = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.",
            channel: .typed, room: "p10-review", latticeAnchor: LatticeAnchor(udcCode: "500"),
            addedBy: "p10-human", embeddingModelID: "test-v1", eventTime: now), now: now)
        let scorer = ScriptedFilingScorer()
        try await kit.activateLatticeScorer(.init(scorer: scorer, catalog: catalog, policy: policy), for: handle)
        let report = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog,
            policy: policy, now: now)
        #expect(report.scored == 1)
        let suggestion = try #require(try await kit.reviewLatticeScores(handle,
            sourceIDs: [source.id], catalog: catalog, policy: policy).first)
        #expect(suggestion.suggestedCode == "600")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.getDrawers(ids: [source.id]).first?.udcCode == "500")
        let applied = try await kit.applyLatticeScores(handle,
            requests: [.init(resultID: suggestion.resultID, sourceID: source.id,
                expectedSourceRevisionDigest: suggestion.sourceRevisionDigest)],
            catalog: catalog, policy: policy, actorID: "reviewer@example.test", now: now)
        #expect(applied.first?.disposition == .applied)
        #expect(try await estate.getDrawers(ids: [source.id]).first?.udcCode == "600")
        #expect(try await kit.reviewLatticeScores(handle,
            sourceIDs: [source.id], catalog: catalog, policy: policy).isEmpty)
        let trail = try await estate.auditTrail(rowID: source.id)
        #expect(trail.contains { event in
            event.reason?.contains(suggestion.resultID) == true && event.actor == "reviewer@example.test"
        })
    }

    @Test func staleAndProfileSpecificThresholdRefuseApply() async throws {
        let (kit, handle, catalog, policy) = try await fixture()
        let source = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.",
            channel: .typed, room: "p10-stale", latticeAnchor: LatticeAnchor(udcCode: "500"),
            addedBy: "p10-human", embeddingModelID: "test-v1", eventTime: now), now: now)
        let scorer = ScriptedFilingScorer()
        _ = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        let suggestion = try #require(try await kit.reviewLatticeScores(handle,
            sourceIDs: [source.id], catalog: catalog, policy: policy).first)
        let estate = try await kit.estate(for: handle)
        try await estate.reanchorAnchor(rowID: source.id, toLattice: LatticeAnchor(udcCode: "700"),
            changedBy: "human", reason: "human corrected filing", now: now)
        let stale = try await kit.applyLatticeScores(handle,
            requests: [.init(resultID: suggestion.resultID, sourceID: source.id,
                expectedSourceRevisionDigest: suggestion.sourceRevisionDigest)],
            catalog: catalog, policy: policy, actorID: "reviewer@example.test", now: now)
        #expect(stale.first?.disposition == .stale)
        #expect(try await estate.getDrawers(ids: [source.id]).first?.udcCode == "700")
        let stricter = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v2",
            qualityRanks: [scorer.policyProfileID: 1], minimumScoreByProfile: [scorer.policyProfileID: 0.95])
        #expect(try await kit.reviewLatticeScores(handle, sourceIDs: [source.id],
            catalog: catalog, policy: stricter).isEmpty)
    }
}
