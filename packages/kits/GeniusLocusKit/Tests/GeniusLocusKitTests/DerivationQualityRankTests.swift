import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit
import SubstrateTypes

/// The per-result quality rank (`derivation_results.quality_rank`) and the
/// receiver restoring its best surviving result when the accepted one is
/// deleted. Rust twins: the `sqlite_*rank*` and `*survivor*` tests in
/// `rust/src/derivations/fact_adapter_sqlite_tests/receiver_rank_tests.rs`.
@Suite("Per-result quality rank and the receiver restore", .serialized)
struct DerivationQualityRankTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let storage: InMemoryStorage
        let work: WorkKey
        let policies: DerivationReceiverPolicies
        let sourceLength: Int
        let source: Drawer
    }

    /// One fact source and receiver policies that rank three quality
    /// profiles: best 9, strong 5, weak 2.
    func fixture(_ owner: String) async throws -> Fixture {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        let source = try await kit.capture(handle, CaptureFrame(content: "A friendly hello.", channel: .typed, room: "rank",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now)
        let work = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: source)
        let policy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
            catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision,
            qualityRanks: ["best": 9, "strong": 5, "weak": 2])
        return Fixture(kit: kit, handle: handle, storage: storage, work: work,
            policies: DerivationReceiverPolicies(accepted: [policy]), sourceLength: source.content.utf8.count, source: source)
    }

    /// A staged complete-empty result for the fixture's work under `profile`
    /// (an empty result needs no fact rows, so only the rank decides).
    func staged(_ f: Fixture, _ profile: String, at offset: Int64,
                recipe: String = "recipe") async throws -> DerivationResult {
        let result = try publication(f, profile, at: offset, recipe: recipe)
        try await DerivationStore(storage: f.storage).stage(result)
        return result
    }

    /// The complete-empty publication `staged` stages, not yet staged.
    func publication(_ f: Fixture, _ profile: String, at offset: Int64,
                     recipe: String = "recipe") throws -> DerivationResult {
        let shape = FactDerivationAdapter.shapeID
        return try DerivationResult(workKey: f.work, producerDeviceID: "peer", packageID: "model@1",
            providerRecipeID: recipe, qualityProfileID: profile, outcome: .completeEmpty,
            coverage: DerivationCoverage(requestedShapeIDs: [shape],
                coveredRangesByShape: [shape: [SourceByteRange(start: 0, end: f.sourceLength)]], complete: true),
            artifactRefs: [], createdAt: EpochMillis.from(now) + offset)
    }

    func storedRank(_ f: Fixture, _ result: DerivationResult) async throws -> Int64? {
        let row = try await f.storage.rowStore.query(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(result.resultID)),
            orderBy: [], limit: 1, offset: nil).first
        if case let .int(rank)? = row?["quality_rank"] { return rank }
        return nil
    }

    /// The delete a peer's discard or retraction sends by sync.
    func deleteBySync(_ f: Fixture, _ result: DerivationResult) async throws {
        _ = try await f.storage.rowStore.delete(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(result.resultID)))
    }

    /// Makes `recipe` this estate's active fact-extractor recipe in LocusKit's
    /// registry, as `activateFactExtractor` leaves it.
    private func activateRecipe(_ f: Fixture, _ recipe: String) async throws {
        let registry = FactExtractorModelStore(storage: f.storage)
        try await registry.upsert(FactExtractorModelRow(recipeID: recipe, providerID: "test", modelID: "model",
            modelVersion: "1", schemaVersion: "1", extractorKind: "test", maximumInputCharacters: 1_000,
            maximumFactsPerSource: 8))
        _ = try await registry.activate(recipeID: recipe)
    }

    @Test("the receiver selects the active recipe's result at equal rank, whichever identity is lower and whichever arrives first",
          arguments: [("old", false), ("old", true), ("new", false), ("new", true)])
    func receiverSelectsTheActiveRecipe(active: String, activeArrivesFirst: Bool) async throws {
        let f = try await fixture("rank-active-\(active)-\(activeArrivesFirst)")
        try await activateRecipe(f, active)
        let old = try await staged(f, "strong", at: 1, recipe: "old")
        let new = try await staged(f, "strong", at: 2, recipe: "new")
        let (winner, loser) = active == "new" ? (new, old) : (old, new)
        let (first, second) = activeArrivesFirst ? (winner, loser) : (loser, winner)
        #expect(try await f.kit.acceptTransferredDerivation(f.handle, resultID: first.resultID, policies: f.policies, now: now) == .accepted)
        #expect(try await f.kit.acceptTransferredDerivation(f.handle, resultID: second.resultID, policies: f.policies, now: now)
            == (activeArrivesFirst ? .retained : .accepted))
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == winner.resultID)
        try await f.kit.close(f.handle)
    }

    @Test("the receiver keeps rank above the active recipe and retains a same-recipe replay without writing the pointer")
    func receiverKeepsRankAndRetainsAReplay() async throws {
        let f = try await fixture("rank-active-replay")
        try await activateRecipe(f, "new")
        let ranked = try await staged(f, "best", at: 1, recipe: "old")
        let active = try await staged(f, "strong", at: 2, recipe: "new")
        _ = try await f.kit.acceptTransferredDerivation(f.handle, resultID: active.resultID, policies: f.policies, now: now)
        #expect(try await f.kit.acceptTransferredDerivation(f.handle, resultID: ranked.resultID, policies: f.policies, now: now) == .accepted,
            "a higher rank wins over the active recipe")

        let g = try await fixture("rank-active-replay-same")
        try await activateRecipe(g, "new")
        let one = try await staged(g, "strong", at: 1, recipe: "new"), two = try await staged(g, "strong", at: 2, recipe: "new")
        let (lower, higher) = one.resultID < two.resultID ? (one, two) : (two, one)
        #expect(try await g.kit.acceptTransferredDerivation(g.handle, resultID: higher.resultID, policies: g.policies, now: now) == .accepted)
        let pointer = try await g.storage.rowStore.query(table: "derivation_acceptance", where: nil, orderBy: [], limit: nil, offset: nil).map(\.values)
        #expect(try await g.kit.acceptTransferredDerivation(g.handle, resultID: lower.resultID, policies: g.policies, now: now) == .retained,
            "the lower-identity replay of the same recipe and content does not move the pointer")
        #expect(try await g.storage.rowStore.query(table: "derivation_acceptance", where: nil, orderBy: [], limit: nil, offset: nil).map(\.values) == pointer)
        try await f.kit.close(f.handle)
        try await g.kit.close(g.handle)
    }

    @Test("commit records this device's rank on an accepted and on a retained result; an unranked row has none")
    func commitRecordsTheLocalRank() async throws {
        let f = try await fixture("rank-recorded")
        let strong = try await staged(f, "strong", at: 1)
        let weak = try await staged(f, "weak", at: 2)
        #expect(try await storedRank(f, strong) == nil, "a staged row carries no rank until this device ranks it")
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        #expect(try await storedRank(f, strong) == 5)
        #expect(try await storedRank(f, weak) == 2, "a retained result records its rank too")
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == strong.resultID)
        try await f.kit.close(f.handle)
    }
}
