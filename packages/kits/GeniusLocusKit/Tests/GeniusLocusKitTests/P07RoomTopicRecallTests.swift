import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

private struct P07RecallFixture: Decodable {
    struct Source: Decodable { let id: String; let chestID: String; let text: String; let rawSensitivity: Int64 }
    let roomName: String; let query: String; let sources: [Source]; let excludedSources: [Source]
    let expectedFirstChestID: String; let reliabilityLabels: [String]; let admittedVocabulary: [String]
    let forbiddenLabels: [String]; let rank: Int; let maxIterations: Int; let seed: UInt64; let minimumSources: Int
    let limit: Int; let evidenceLimit: Int
    var options: RoomTopicBuildOptions { .init(rank: rank, maxIterations: maxIterations, seed: seed, minimumSources: minimumSources) }
    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P07-room-topics.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

@Suite("P07 Q06 room topic consumer", .serialized)
struct P07RoomTopicRecallTests {
    private struct Environment {
        let fixture: P07RecallFixture; let kit: GeniusLocusKit; let handle: EstateHandle
        let estate: LocusKit.Estate; let corpus: CorpusContentEngine
        let roomID: String; let otherRoomID: String; let chestIDs: [String: String]
        let sources: [String: Drawer]; let now: Date
    }
    private func seed() async throws -> Environment {
        let f = try P07RecallFixture.load(); let now = Date(timeIntervalSince1970: 1_790_000_000)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit(); let owner = OwnerCredentials(ownerIdentifier: "p07-topic-tests")
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: .init(
            estateName: "P07 room topics", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none), embeddingModels: [.deterministic], now: now)
        let estate = try await kit.estate(for: handle)
        // Provision attaches Corpus to the canonical Drawer source. Capture is
        // the source write; direct Corpus ingest is correctly forbidden here.
        let corpus = try #require(await kit.corpusKits[handle])
        var sources: [String: Drawer] = [:]
        for source in f.sources + f.excludedSources {
            let sensitivity: AdjectiveSensitivity = switch source.rawSensitivity {
            case 16: .elevated; case 32: .restricted; case 48: .secret; default: .normal
            }
            let drawer = try await kit.capture(handle, CaptureFrame(content: source.text, channel: .typed,
                room: f.roomName, latticeAnchor: .udc("000"), addedBy: "p07-tests",
                embeddingModelID: "deterministic", sensitivity: sensitivity, wing: "Engineering"), now: now.addingTimeInterval(TimeInterval(sources.count)))
            sources[source.id] = drawer
        }
        let first = try #require(sources[f.sources[0].id])
        let roomUUID = try #require(UUID(uuidString: first.parentNodeId))
        var chests: [String: String] = [:]
        // Build a small real two-chest estate via the existing NodeStore rather
        // than capturing 500 records solely to trigger the normal rebin duty.
        for (index, key) in Set((f.sources + f.excludedSources).map(\.chestID)).sorted().enumerated() {
            let name = NodeStore.chestName(lowKeyHex: String(repeating: "0", count: 127) + String(index),
                hidden: index > 1, ordinal: 0)
            let node = try await estate.nodeStore.createChest(roomId: roomUUID, name: name, now: now)
            chests[key] = node.id.uuidString.lowercased()
            let ids = (f.sources + f.excludedSources).filter { $0.chestID == key }.compactMap { sources[$0.id]?.id }
            _ = try await storage.rowStore.update(table: "drawers", values: ["parent_node_id": .text(node.id.uuidString)],
                where: .in(Column(table: "drawers", name: "id"), ids.map { .text($0) }))
        }
        var other: [Drawer] = []
        for source in f.sources.suffix(3) {
            let drawer = try await kit.capture(handle, CaptureFrame(content: source.text, channel: .typed,
                room: "Orchard reference", latticeAnchor: .udc("000"), addedBy: "p07-tests",
                embeddingModelID: "deterministic", wing: "Engineering"), now: now.addingTimeInterval(TimeInterval(sources.count + other.count)))
            other.append(drawer)
        }
        let otherFirst = try #require(other.first); let otherUUID = try #require(UUID(uuidString: otherFirst.parentNodeId))
        _ = try await estate.rebinRoom(wing: "Engineering", room: "Orchard reference", now: now)
        try await kit.awaitEncodeDrain(for: handle)
        return .init(fixture: f, kit: kit, handle: handle, estate: estate, corpus: corpus,
            roomID: roomUUID.uuidString.lowercased(), otherRoomID: otherUUID.uuidString.lowercased(),
            chestIDs: chests, sources: sources, now: now)
    }
    private func read(_ e: Environment, room: String? = nil, filter: LocusKit.Filter = .unconfirmed) async throws -> SignalReadResult {
        try await e.kit.querySignal(e.handle, .init(query: e.fixture.query,
            signal: .init(kind: .topic, model: "nmf", scope: .room(room ?? e.roomID)),
            mode: "only", filter: filter, limit: e.fixture.limit, budget: 16))
    }

    @Test("Q06 routes the selected topic signal to ranked chests with useful labels and verbatim authorized evidence")
    func publicTopicReadHasLabelsAndEvidence() async throws {
        let e = try await seed(); let f = e.fixture
        let missing = try await read(e)
        #expect(missing.items.isEmpty && missing.readReceipt.availability != "available" && missing.readReceipt.generation == nil)
        let built = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.roomID, now: e.now, options: f.options)
        #expect(built.completed && built.covered == f.sources.count)
        let result = try await read(e)
        #expect(result.resultKind == "containers" && result.readReceipt.availability == "available")
        #expect(result.readReceipt.resolvedModelID == "nmf-v1/\(e.roomID)")
        #expect(result.readReceipt.representation == "nmf-fp32" && result.readReceipt.generation == built.newGeneration)
        #expect(result.readReceipt.fallback == "none" && result.readReceipt.candidateOrigin == "selected_signal")
        let first = try #require(result.items.first)
        #expect(first.id.lowercased() == e.chestIDs[f.expectedFirstChestID])
        let labels = try #require(first.topic?.labels)
        #expect(!Set(labels).isDisjoint(with: f.reliabilityLabels))
        #expect(Set(labels).isDisjoint(with: ["orchard", "fruit", "soil"]),
            "labels describe the returned chest's strongest topics, not every topic in the room")
        let allowed = Set(f.sources.compactMap { e.sources[$0.id]?.id })
        for item in result.items {
            let metadata = try #require(item.topic)
            #expect(metadata.topicSpace == result.readReceipt.generation)
            #expect(Set(metadata.labels).isSubset(of: Set(f.admittedVocabulary)))
            #expect(Set(metadata.labels).isDisjoint(with: f.forbiddenLabels))
            #expect(Set(metadata.memberSourceIDs).isSubset(of: allowed))
            let evidence = try #require(item.container?.representativeSources)
            #expect(!evidence.isEmpty)
            for row in evidence {
                #expect(allowed.contains(row.id))
                let original = try #require(e.sources.values.first { $0.id == row.id })
                #expect(row.content == original.content)
                let current = try await e.estate.getDrawers(ids: [row.id])
                #expect(current.first?.parentNodeId.lowercased() == item.id.lowercased())
            }
        }
        let bounded = try await e.kit.queryRoomTopics(e.handle, roomID: e.roomID, query: f.query,
            filter: .contentMatches("orchard"), limit: 1, evidenceLimit: 1, budget: 1)
        #expect(bounded.items.allSatisfy { $0.id.lowercased() != e.chestIDs[f.expectedFirstChestID] })
        #expect(bounded.items.allSatisfy { $0.container?.representativeSources.count == 1 })
        let denied = try await read(e, filter: .inWing("Unrelated wing"))
        #expect(denied.items.isEmpty && denied.readReceipt.generation == built.newGeneration)
        try await e.kit.close(e.handle)
    }

    @Test("sensitivity, expunge and rebin invalidate the affected room while an unchanged sibling stays readable")
    func lifecycleInvalidatesRoomWithoutContaminatingSibling() async throws {
        let e = try await seed(); let f = e.fixture
        _ = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.roomID, now: e.now, options: f.options)
        let other = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.otherRoomID, now: e.now, options: f.options)
        #expect(other.completed)
        let privateID = try #require(e.sources["reliability-a"]?.id)
        try await e.kit.mutate(e.handle, .init(rowID: privateID, kind: .correctSensitivity(.restricted)), now: e.now)
        let privateRead = try await read(e)
        #expect(privateRead.items.isEmpty && privateRead.readReceipt.availability != "available" && privateRead.readReceipt.generation == nil)
        #expect(try await read(e, room: e.otherRoomID).readReceipt.generation == other.newGeneration)
        _ = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.roomID, now: e.now.addingTimeInterval(1), options: f.options)
        let deleteID = try #require(e.sources["reliability-b"]?.id)
        _ = try await e.kit.expunge(e.handle, ExpungeFrame(rowID: deleteID, reason: "P07 deletion", confirmation: true), now: e.now)
        let deleted = try await read(e)
        #expect(deleted.items.isEmpty && deleted.readReceipt.availability != "available")
        _ = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.roomID, now: e.now.addingTimeInterval(2), options: f.options)
        _ = try await e.estate.rebinRoom(wing: "Engineering", room: f.roomName, now: e.now.addingTimeInterval(3))
        let rebinned = try await read(e)
        #expect(rebinned.items.isEmpty && rebinned.readReceipt.availability != "available")
        #expect(try await read(e, room: e.otherRoomID).readReceipt.generation == other.newGeneration)
        try await e.kit.close(e.handle)
    }

    @Test("capture leaves topic debt and under-floor rooms report unavailable without on-read training")
    func captureDriftAndFloorAreReported() async throws {
        let e = try await seed(); let f = e.fixture
        let built = try await e.kit.rebuildRoomTopics(e.handle, roomID: e.roomID, now: e.now, options: f.options)
        #expect(built.completed)
        let extra = try await e.kit.capture(e.handle, CaptureFrame(content: "reliability retry timeout", channel: .typed,
            room: f.roomName, latticeAnchor: .udc("000"), addedBy: "p07-tests", embeddingModelID: "deterministic", wing: "Engineering"), now: e.now.addingTimeInterval(TimeInterval(e.sources.count + 3)))
        let drift = try await read(e)
        #expect(drift.items.isEmpty && drift.readReceipt.availability != "available" && drift.readReceipt.generation == nil)
        let lone = try await e.kit.capture(e.handle, CaptureFrame(content: "reliability retry timeout", channel: .typed,
            room: "Below floor", latticeAnchor: .udc("000"), addedBy: "p07-tests", embeddingModelID: "deterministic", wing: "Engineering"), now: e.now.addingTimeInterval(TimeInterval(e.sources.count + 4)))
        let roomID = lone.parentNodeId.lowercased()
        _ = try await e.estate.rebinRoom(wing: "Engineering", room: "Below floor", now: e.now)
        let under = try await e.kit.rebuildRoomTopics(e.handle, roomID: roomID, now: e.now, options: f.options)
        #expect(!under.completed && under.newGeneration == nil)
        let unavailable = try await read(e, room: roomID)
        #expect(unavailable.items.isEmpty && unavailable.readReceipt.availability != "available" && unavailable.readReceipt.generation == nil)
        try await e.kit.close(e.handle)
    }
}
