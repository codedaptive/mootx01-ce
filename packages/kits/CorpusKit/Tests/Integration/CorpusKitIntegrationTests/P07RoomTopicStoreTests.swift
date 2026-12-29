import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import Testing
import CorpusKitTestSupport

private struct P07StoreFixture: Decodable {
    struct Source: Decodable {
        let id: String; let chestID: String; let text: String
        let rawState: Int64; let rawSensitivity: Int64
        var document: RoomTopicDocument { .init(id: id, chestID: chestID, revision: 1,
            digest: "fixture-v1/\(id)/\(text)", text: text, rawState: rawState, rawSensitivity: rawSensitivity) }
    }
    let roomID: String; let otherRoomID: String; let query: String
    let rank: Int; let maxIterations: Int; let minimumSources: Int; let seed: UInt64
    let maximumNormalizedReconstructionError: Double; let numericMatrix: [[Double]]
    let sources: [Source]; let excludedSources: [Source]
    let expectedFirstChestID: String; let admittedVocabulary: [String]; let reliabilityLabels: [String]
    let forbiddenLabels: [String]; let limit: Int
    var documents: [RoomTopicDocument] { sources.map(\.document) }
    var allowed: Set<String> { Set(sources.map(\.id)) }
    var options: RoomTopicBuildOptions { .init(rank: rank, maxIterations: maxIterations, seed: seed, minimumSources: minimumSources) }
    static func load() throws -> Self {
        let kits = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf:
            kits.appendingPathComponent("GeniusLocusKit/Tests/Fixtures/adr032033/P07-room-topics.json")))
    }
}

@Suite("P07 coherent room topics", .serialized, .scratchDirectory)
struct P07RoomTopicStoreTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_000)
    private func open(_ configuration: EstateConfiguration) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: configuration)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        return storage
    }
    private func configuration() -> EstateConfiguration {
        .init(estateID: UUID(), backend: .sqlite(url: TestScratch.directory
            .appendingPathComponent("p07-topics-\(UUID().uuidString).sqlite")))
    }

    private func stripMemberMetadata(storage: any Storage, roomID: String,
                                     fields: Set<String> = ["state", "tier"]) async throws {
        let model = try RoomTopicStore.modelID(roomID: roomID)
        let generations = try await storage.rowStore.query(table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)),
            orderBy: [], limit: 1, offset: nil)
        guard case let .int(generation)? = generations.first?["serving_generation"] else {
            Issue.record("no serving generation for \(model)"); return
        }
        let bases = BasisStore(storage: storage)
        let key = "\(model)@\(generation)"
        let persisted = try #require(try await bases.load(modelID: key, modelVersion: "1.1.0"))
        var json = try #require(try JSONSerialization.jsonObject(with: persisted.basis) as? [String: Any])
        let members = try #require(json["members"] as? [[String: Any]])
        #expect(members.allSatisfy { $0["state"] != nil && $0["tier"] != nil }, "a fresh build stores state and tier")
        json["members"] = members.map { $0.filter { !fields.contains($0.key) } }
        try await bases.upsert(.init(modelID: key, modelVersion: "1.1.0",
            basis: try JSONSerialization.data(withJSONObject: json), trainedAt: now,
            trainedChunkCount: persisted.trainedChunkCount))
    }

    @Test("two-topic reconstruction meets a numeric tolerance and ranks chests after reopening without fitting again")
    func fitRankLabelsAndDurableGeneration() async throws {
        let f = try P07StoreFixture.load(); let config = configuration(); let storage = try await open(config)
        let vectors = try VectorStore.shared(for: storage); let store = RoomTopicStore(storage: storage, vectorStore: vectors)
        let built = try await store.build(roomID: f.roomID, membershipRevision: "fixture-membership-v1",
            cohort: f.documents, options: f.options, now: now, stillCurrent: { true }, shouldCancel: { false })
        #expect(built.completed && built.covered == f.sources.count)
        #expect(built.rank == f.rank && built.iterations > 0 && built.iterations <= f.maxIterations)
        let generation = try #require(built.newGeneration)
        #expect(!generation.isEmpty)
        let error = Double(built.reconstructionError)
        let cells = f.numericMatrix.reduce(0) { $0 + $1.count }
        let energy = f.numericMatrix.flatMap { $0 }.reduce(0) { $0 + $1 * $1 }
        #expect(error.isFinite && error >= 0)
        #expect(error * error * Double(cells) / energy <= f.maximumNormalizedReconstructionError,
            "assert reconstruction quality, never a particular permutation of latent topic columns")
        let read = try #require(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
            currentDocuments: f.documents, allowedSourceIDs: f.allowed))
        #expect(read.generation == generation && read.rank == f.rank)
        #expect(read.modelID == "nmf-v1/\(f.roomID)")
        #expect(read.chests.first?.chestID == f.expectedFirstChestID)
        #expect(read.chests.allSatisfy { $0.score.isFinite && $0.score >= 0 && Set($0.sourceIDs).isSubset(of: f.allowed) })
        let labels = Set(read.topics.flatMap(\.labels))
        #expect(!labels.isEmpty && labels.isSubset(of: Set(f.admittedVocabulary)))
        #expect(!labels.isDisjoint(with: f.reliabilityLabels))
        for chest in Set(f.sources.map(\.chestID)) {
            let rows = try await storage.rowStore.query(table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(chest)),
                .eq(Column(table: "vectors", name: "model_id"), .text(read.modelID))]), orderBy: [], limit: nil, offset: nil)
            #expect(rows.count == 1)
            let payload = try #require(try await vectors.getPayload(itemID: chest, vectorIndex: 3, modelID: read.modelID))
            #expect(payload.kind == .container && payload.dim == UInt32(f.rank),
                "kind 3 is the container payload kind, independently of vector_index")
        }
        for source in f.sources {
            let rows = try await storage.rowStore.query(table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(source.id)),
                .eq(Column(table: "vectors", name: "model_id"), .text(read.modelID))]), orderBy: [], limit: nil, offset: nil)
            #expect(rows.isEmpty, "NMF persists container vectors, not a per-drawer vector family")
        }
        await storage.close()
        let reopened = try await open(config)
        let reopenedStore = RoomTopicStore(storage: reopened, vectorStore: try VectorStore.shared(for: reopened))
        let restored = try #require(try await reopenedStore.query(roomID: f.roomID, query: f.query, limit: f.limit,
            currentDocuments: f.documents, allowedSourceIDs: f.allowed))
        #expect(restored.generation == generation)
        #expect(restored.chests.map(\.chestID) == read.chests.map(\.chestID))
        #expect(restored.topics.map(\.labels) == read.topics.map(\.labels))
        await reopened.close()
    }

    @Test("source rewrite, removal, sensitivity change and chest rebin make a contaminated generation unavailable")
    func sourceChangesInvalidateWholeRoom() async throws {
        let f = try P07StoreFixture.load(); let storage = try await open(configuration())
        let store = RoomTopicStore(storage: storage, vectorStore: try VectorStore.shared(for: storage))
        let built = try await store.build(roomID: f.roomID, membershipRevision: "v1", cohort: f.documents,
            options: f.options, now: now, stillCurrent: { true }, shouldCancel: { false })
        #expect(built.completed)
        let first = f.sources[0]
        func changed(text: String = "revised vocabulary", chestID: String? = nil, sensitivity: Int64 = 0) -> [RoomTopicDocument] {
            [.init(id: first.id, chestID: chestID ?? first.chestID, revision: 2, digest: "changed-v2",
                text: text, rawState: 0, rawSensitivity: sensitivity)] + Array(f.documents.dropFirst())
        }
        let state = RoomTopicDocument(id: first.id, chestID: first.chestID, revision: 1,
            digest: first.document.digest, text: first.text, rawState: 1, rawSensitivity: 0)
        let tier = RoomTopicDocument(id: first.id, chestID: first.chestID, revision: 1,
            digest: first.document.digest, text: first.text, rawState: 0, rawSensitivity: 16)
        let mutations = [("rewrite", changed()), ("removed", Array(f.documents.dropFirst())),
            ("private", changed(text: first.text, sensitivity: 32)),
            ("rebin", changed(text: first.text, chestID: f.sources[3].chestID)),
            ("state 1", [state] + Array(f.documents.dropFirst())),
            ("tier 16", [tier] + Array(f.documents.dropFirst()))]
        for (name, current) in mutations {
            #expect(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
                currentDocuments: current, allowedSourceIDs: f.allowed) == nil, "\(name)")
        }
        try await stripMemberMetadata(storage: storage, roomID: f.roomID)
        #expect(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
            currentDocuments: f.documents, allowedSourceIDs: f.allowed) == nil, "missing stored state and tier")
        #expect(try await store.query(roomID: f.otherRoomID, query: f.query, limit: f.limit,
            currentDocuments: f.documents, allowedSourceIDs: f.allowed) == nil,
            "a room cannot borrow another room's factor or generation")
        await storage.close()
    }

    @Test("under-floor, cancelled and changed-cohort builds never become current")
    func interruptedBuildAndMinimumFloor() async throws {
        let f = try P07StoreFixture.load(); let storage = try await open(configuration())
        let store = RoomTopicStore(storage: storage, vectorStore: try VectorStore.shared(for: storage))
        let short = Array(f.documents.prefix(f.minimumSources - 1))
        let under = try await store.build(roomID: f.roomID, membershipRevision: "under-floor", cohort: short,
            options: f.options, now: now, stillCurrent: { true }, shouldCancel: { false })
        #expect(!under.completed && under.newGeneration == nil)
        #expect(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
            currentDocuments: short, allowedSourceIDs: f.allowed) == nil)
        let initial = try await store.build(roomID: f.roomID, membershipRevision: "v1", cohort: f.documents,
            options: f.options, now: now, stillCurrent: { true }, shouldCancel: { false })
        let old = try #require(initial.newGeneration)
        for cancellation in [true, false] {
            let refused = try await store.build(roomID: f.roomID, membershipRevision: "attempt-v2", cohort: f.documents,
                options: f.options, now: now.addingTimeInterval(1), stillCurrent: { cancellation },
                shouldCancel: { cancellation })
            #expect(!refused.completed && refused.newGeneration == nil)
            let retained = try #require(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
                currentDocuments: f.documents, allowedSourceIDs: f.allowed))
            #expect(retained.generation == old, "an incomplete replacement cannot publish a partial factor/chest generation")
        }
        await storage.close()
    }

    @Test("the producer rejects private cohort members and read authorization applies before selecting containers")
    func privateCohortAndAuthorizedEvidence() async throws {
        let f = try P07StoreFixture.load(); let storage = try await open(configuration())
        let store = RoomTopicStore(storage: storage, vectorStore: try VectorStore.shared(for: storage))
        for excluded in f.excludedSources {
            await #expect(throws: RoomTopicError.self) {
                _ = try await store.build(roomID: f.roomID, membershipRevision: "private-cohort",
                    cohort: f.documents + [excluded.document], options: f.options, now: now,
                    stillCurrent: { true }, shouldCancel: { false })
            }
        }
        _ = try await store.build(roomID: f.roomID, membershipRevision: "v1", cohort: f.documents,
            options: f.options, now: now, stillCurrent: { true }, shouldCancel: { false })
        let onlyOrchard = Set(f.sources.filter { $0.chestID != f.expectedFirstChestID }.map(\.id))
        let restricted = try #require(try await store.query(roomID: f.roomID, query: f.query, limit: 1,
            currentDocuments: f.documents, allowedSourceIDs: onlyOrchard))
        #expect(restricted.chests.allSatisfy { $0.chestID != f.expectedFirstChestID && Set($0.sourceIDs).isSubset(of: onlyOrchard) })
        let none = try #require(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
            currentDocuments: f.documents, allowedSourceIDs: []))
        #expect(none.chests.isEmpty)
        await storage.close()
    }
    @Test func membershipDriftUsesTenPercentAndRebinIsImmediate() async throws {
        let f = try P07StoreFixture.load(); let storage = try await open(configuration())
        let store = RoomTopicStore(storage: storage, vectorStore: try VectorStore.shared(for: storage))
        let documents: [RoomTopicDocument] = (0..<20).map { i in
            let source = f.documents[i % f.documents.count]
            return .init(id: "member-\(i)", chestID: source.chestID, revision: 1,
                digest: "v1-\(i)", text: source.text, rawState: 0, rawSensitivity: 0)
        }
        let built = try await store.build(roomID: f.roomID, membershipRevision: "twenty",
            cohort: documents, options: f.options, now: now, stillCurrent: { true })
        #expect(built.completed)
        func added(_ n: Int) -> RoomTopicDocument { .init(id: "new-\(n)", chestID: documents[0].chestID,
            revision: 1, digest: "new-\(n)", text: documents[0].text, rawState: 0, rawSensitivity: 0) }
        let moved = RoomTopicDocument(id: documents[0].id, chestID: "moved-chest", revision: 1,
            digest: documents[0].digest, text: documents[0].text, rawState: 0, rawSensitivity: 0)
        let state = RoomTopicDocument(id: documents[0].id, chestID: documents[0].chestID, revision: 1,
            digest: documents[0].digest, text: documents[0].text, rawState: 1, rawSensitivity: 0)
        let tier = RoomTopicDocument(id: documents[0].id, chestID: documents[0].chestID, revision: 1,
            digest: documents[0].digest, text: documents[0].text, rawState: 0, rawSensitivity: 16)
        let cases: [(String, [RoomTopicDocument], Bool)] = [
            ("one added", documents + [added(1)], false),
            ("two added", documents + [added(1), added(2)], true),
            ("one removed", Array(documents.dropFirst()), true),
            ("rebin", [moved] + Array(documents.dropFirst()), true),
            ("state changed", [state] + Array(documents.dropFirst()), true),
            ("repeated id, changed state last", documents + [state], true),
            ("repeated id, original state last", [state] + documents, false),
            ("tier changed", [tier] + Array(documents.dropFirst()), true),
        ]
        for (name, current, expected) in cases {
            #expect(try await store.needsRebuild(roomID: f.roomID, currentDocuments: current) == expected, "\(name)")
            #expect((try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
                currentDocuments: current) == nil) == expected, "\(name)")
        }
        try await stripMemberMetadata(storage: storage, roomID: f.roomID)
        #expect(try await store.needsRebuild(roomID: f.roomID, currentDocuments: documents),
            "legacy basis without state and tier")
        for field in ["state", "tier"] {
            let rebuilt = try await store.build(roomID: f.roomID, membershipRevision: "twenty",
                cohort: documents, options: f.options, now: now, stillCurrent: { true })
            #expect(rebuilt.completed)
            try await stripMemberMetadata(storage: storage, roomID: f.roomID, fields: [field])
            #expect(try await store.needsRebuild(roomID: f.roomID, currentDocuments: documents), "missing \(field)")
            #expect(try await store.query(roomID: f.roomID, query: f.query, limit: f.limit,
                currentDocuments: documents) == nil, "missing \(field)")
        }
        await storage.close()
    }

    @Test func membershipNeedsRebuild() async throws {
        let f = try P07StoreFixture.load()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        let store = RoomTopicStore(storage: storage, vectorStore: try VectorStore.shared(for: storage))
        let documents: [RoomTopicDocument] = (0..<20).map { i in
            let source = f.documents[i % f.documents.count]
            return .init(id: "member-\(i)", chestID: source.chestID, revision: 1,
                digest: "v1-\(i)", text: source.text, rawState: 0, rawSensitivity: 0)
        }
        let built = try await store.build(roomID: f.roomID, membershipRevision: "twenty",
            cohort: documents, options: f.options, now: now, stillCurrent: { true })
        #expect(built.completed)
        let rows = documents.map { RoomTopicMembershipRow(id: $0.id, chestID: $0.chestID, rawState: 0, rawSensitivity: 0) }
        func added(_ n: Int) -> RoomTopicMembershipRow {
            .init(id: "new-\(n)", chestID: rows[0].chestID, rawState: 0, rawSensitivity: 0)
        }
        func first(chest: String? = nil, state: Int64 = 0, tier: Int64 = 0) -> [RoomTopicMembershipRow] {
            [.init(id: rows[0].id, chestID: chest ?? rows[0].chestID, rawState: state, rawSensitivity: tier)]
                + Array(rows.dropFirst())
        }
        let cases: [(name: String, room: String, membership: [RoomTopicMembershipRow], expected: Bool)] = [
            ("other room, two rows", f.otherRoomID, Array(rows.prefix(2)), false),
            ("other room, three rows", f.otherRoomID, Array(rows.prefix(3)), true),
            ("identical membership", f.roomID, rows, false),
            ("one new id", f.roomID, rows + [added(1)], false),
            ("two new ids", f.roomID, rows + [added(1), added(2)], true),
            ("one removed id", f.roomID, Array(rows.dropFirst()), true),
            ("two removed ids", f.roomID, Array(rows.dropFirst(2)), true),
            ("member-0 chest moved", f.roomID, first(chest: "moved-chest"), true),
            ("member-0 state 1", f.roomID, first(state: 1), true),
            ("member-0 tier 16", f.roomID, first(tier: 16), true),
        ]
        for row in cases {
            #expect(try await store.membershipNeedsRebuild(roomID: row.room, membership: row.membership) == row.expected,
                "\(row.name)")
        }
        try await stripMemberMetadata(storage: storage, roomID: f.roomID)
        #expect(try await store.membershipNeedsRebuild(roomID: f.roomID, membership: rows),
            "legacy basis without state and tier, identical membership")
        for field in ["state", "tier"] {
            let rebuilt = try await store.build(roomID: f.roomID, membershipRevision: "twenty",
                cohort: documents, options: f.options, now: now, stillCurrent: { true })
            #expect(rebuilt.completed)
            try await stripMemberMetadata(storage: storage, roomID: f.roomID, fields: [field])
            #expect(try await store.membershipNeedsRebuild(roomID: f.roomID, membership: rows), "missing \(field)")
        }
        await storage.close()
    }
}
