// IDLookupBothSpellingsTests.swift
//
// GeniusLocusKit id lookups match both stored spellings (LOCUSKIT_SPEC § ID
// binding). Rust LocusKit writes node ids and drawer ids in lowercase TEXT,
// Swift in uppercase; the rows here are written with Rust's bytes through the
// row store.
//
// - The wing-lexicon fold walks a drawer's parent reference (Swift spelling)
//   up to a wing node Rust wrote (lowercase) and counts the drawer.
// - The anomaly sweep reads the drawers its audit events name: a drawer Rust
//   filed, whose id is lowercase, still puts its room back on the owed list.

import CorpusKit
@_spi(Testing) import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitPostgreSQL
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

@Suite("GLK id lookups match both spellings")
struct IDLookupBothSpellingsTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    /// A node row as Rust writes it: lowercase `id` and `parent_id` text.
    private func insertRustNode(_ storage: any Storage, id: UUID, parent: UUID, name: String, depth: Int64) async throws {
        let now = Date(timeIntervalSince1970: 1_000)
        var clock = HLCGenerator(nodeID: 0)
        _ = try await storage.rowStore.insert(table: "nodes", values: [
            "id": .text(id.uuidString.lowercased()),
            "parent_id": .text(parent.uuidString.lowercased()),
            "display_name": .text(name),
            "lookup_name": .text(LocusKit.Node.normalizeLookupName(name)),
            "depth": .int(depth),
            "lifecycle": .int(0),
            "created_hlc": .hlc(try clock.send(now: EpochMillis.from(now))),
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now),
        ])
    }

    @Test func theWingLexiconFoldFindsARustSpelledWing() async throws {
        try await wingLexiconFold(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
    }

    /// The same fold live on PostgreSQL, where the walk's id lookup is a text
    /// in-list against the TEXT `nodes.id`. Skipped unless POSTGRES_TEST_URL is set.
    @Test(.enabled(if: ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"] != nil,
                   "set POSTGRES_TEST_URL to run the live PostgreSQL fold"))
    func liveTheWingLexiconFoldFindsARustSpelledWing() async throws {
        let cs = try #require(ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"])
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 2)))
        do {
            try await wingLexiconFold(storage)
        } catch {
            await storage.close()
            throw error
        }
        print("liveTheWingLexiconFoldFindsARustSpelledWing: ran on PostgreSQL")
        await storage.close()
    }

    private func wingLexiconFold(_ storage: any Storage) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "id-lookup-glk")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let root = try #require(try await NodeStore(storage: storage).rootNode())
        let wing = UUID(uuidString: "a1b2c3d4-0000-4000-8000-00000000000a")!
        let room = UUID(uuidString: "b1b2c3d4-0000-4000-8000-00000000000b")!
        try await insertRustNode(storage, id: wing, parent: root.id, name: "Rust Wing", depth: 1)
        try await insertRustNode(storage, id: room, parent: wing, name: "notes", depth: 2)

        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)

        let drawer = try await kit.capture(handle, CaptureFrame(content: "alpha beta gamma", channel: .typed,
            room: "notes", latticeAnchor: .udc("100"), addedBy: "id-lookup-glk",
            embeddingModelID: "deterministic", wing: "Rust Wing"), now: Self.captureNow)
        // Swift wrote the parent reference in its own spelling; the node row is Rust's.
        #expect(drawer.parentNodeId == room.uuidString)
        let references = try await storage.rowStore.query(
            table: "corpus_provider_count_references", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(references.contains { $0["content_id"] == .text(drawer.id) },
                "the fold walked the drawer up to the Rust-spelled wing and counted it")
    }

    @Test func theAnomalySweepReadsADrawerRustFiled() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "id-lookup-anomaly")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "Id Lookup", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                                          frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        func capture(_ content: String, now: Date) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "cohort",
                latticeAnchor: .udc("000"), addedBy: "id-lookup-anomaly", embeddingModelID: "test-model-v1"), now: now)
        }
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)
        _ = try await capture("first drawer in the cohort room", now: t0)
        let owed = try #require(await kit.anomalySweepOwedContainers(handle, now: t0))
        _ = try await kit.runAnomalySweepBatch(handle, limit: owed.count, now: t0)
        #expect(try await kit.dutyDebt(.anomalySweep, in: handle, now: t0) == 0)

        // A drawer filed after the scoring, held under the id Rust writes.
        let rust = try await capture("second drawer in the cohort room", now: t0.addingTimeInterval(1))
        _ = try await storage.rowStore.update(table: "drawers", values: ["id": .text(rust.id.lowercased())],
            where: .eq(Column(table: "drawers", name: "id"), .text(rust.id)))
        #expect(rust.id != rust.id.lowercased(), "the fixture id carries hex letters")
        let after = try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(1)))
        #expect(after.map(\.room) == ["cohort"], "the room is owed again")
    }

    /// A grant held under both spellings of its id (each port wrote it) reads
    /// as its stricter copy, and a debit never raises a copy's budget. Rust
    /// twin: `grant_store::tests::a_grant_in_both_spellings_reads_as_its_stricter_copy`.
    @Test func aGrantInBothSpellingsReadsAsItsStricterCopy() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "id-lookup-grant")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, federate: true, now: fixedReferenceTime)
        let grant = try await kit.issueGrant(handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate, custodyMode: .mediated, lifetime: .permanent),
            now: Date(timeIntervalSince1970: 1_780_272_000)).grant
        let store = try #require(await kit.grantStore(for: handle))
        let upper = Column(table: "grants", name: "id")
        let row = try #require(try await storage.rowStore.query(
            table: "grants", where: .eq(upper, .text(grant.id.uuidString))).first)
        // The Swift copy holds 10, the Rust copy (lowercase id) 100.
        _ = try await storage.rowStore.update(table: "grants", values: ["inference_budget": .float(10)],
                                              where: .eq(upper, .text(grant.id.uuidString)))
        var copy = row.values
        copy["id"] = .text(grant.id.uuidString.lowercased())
        copy["inference_budget"] = .float(100)
        _ = try await storage.rowStore.insert(table: "grants", values: copy)

        #expect(try await store.get(id: grant.id)?.grant.inferenceRemainingBudget == 10, "the smaller budget")
        #expect(try await store.debitBudget(id: grant.id, amount: 1) == 10)
        let budgets = try await storage.rowStore.query(table: "grants", where: .idEq(upper, grant.id))
            .compactMap { row -> Double? in if case .float(let f)? = row["inference_budget"] { return f }; return nil }
        #expect(budgets == [9, 9], "every copy debited from the smaller budget, none raised")

        // Revoking only the Rust copy revokes the grant.
        _ = try await storage.rowStore.update(
            table: "grants", values: ["revoked_at": .timestamp(Date(timeIntervalSince1970: 1_780_272_100))],
            where: .eq(upper, .text(grant.id.uuidString.lowercased())))
        #expect(try await store.get(id: grant.id)?.revokedAt != nil, "a revoked copy wins")
    }
}
