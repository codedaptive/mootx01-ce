import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite("Reads under a grant fail closed", .serialized)
struct ReadUnderGrantUnauditedReadsTests {
    @Test func transcriptRecallOmitsDrawerWhoseAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open(transcript: true)
        defer { Task { try? await f.kit.close(f.handle) } }
        try await f.prepareTranscript()
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_memory_recall_transcript", arguments: .object([
            "query": .string("read signal git status"),
        ]))
        let matches = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["matches"]?.arrayValue, "\(reply)")
        let ids = matches.compactMap { $0.objectValue?["memory_id"]?.stringValue?.lowercased() }
        #expect(!ids.contains(f.ids[0].lowercased()))
        #expect(ids.contains(f.ids[1].lowercased()))
        #expect(ids.contains(f.ids[2].lowercased()))
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func connectionSearchHidesTunnelWhoseEndpointAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        let hidden = try await f.link(f.ids[2], f.ids[0])
        let visible = try await f.link(f.ids[2], f.ids[1])
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_connection_search", arguments: .object([
            "memory_id": .string(f.ids[2]),
        ]))
        let edges = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["edges"]?.arrayValue)
        let rendered = String(describing: edges).lowercased()
        #expect(!rendered.contains(hidden.lowercased()))
        #expect(rendered.contains(visible.lowercased()))
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func factSearchHidesFactWhoseSourceAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        for (index, predicate) in ["hidden", "visible", "normal"].enumerated() {
            _ = try await f.kit.captureKGFact(f.handle, subject: "Ceres", predicate: predicate,
                object: "asteroid", sourceDrawerID: f.ids[index], addedBy: "test", now: Date())
        }
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_fact_search", arguments: .object(["query": .string("Ceres")]))
        let facts = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue)
        let predicates = facts.compactMap { $0.objectValue?["predicate"]?.stringValue }
        #expect(!predicates.contains("hidden"))
        #expect(predicates.contains("visible"))
        #expect(predicates.contains("normal"))
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func canonicalFactQueryRefillsPastFactWhoseSourceAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        let sources = Array(f.ids.prefix(2)).sorted()
        let store = try await DrawerStore(storage: f.storage, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await f.storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        for (sourceID, city) in [(sources[0], "Hidden"), (sources[1], "Lisbon"), (sources[1], "Porto")] {
            let drawer = try #require(try await f.kit.drawerById(in: f.handle, rowID: sourceID))
            let digest = SHA256.hash(data: Data(drawer.content.utf8)).map { String(format: "%02x", $0) }.joined()
            let fact = KGFact(subject: "Ann", predicate: "lives_in", object: city,
                              sourceDrawerID: sourceID, sourceDigest: digest, filedAt: Date())
            try await store.addKGFact(fact)
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
                catalogID: "fact-shapes-development-v1",
                catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
                shapeID: "location", predicateID: "lives_in", valueType: .text, normalizedValue: city,
                temporalPrecision: nil, assertionKind: .asserted, polarity: .positive, modality: .factual,
                attribution: nil, payloadVersion: 1), factID: fact.id, rowStore: f.storage.rowStore)
        }
        try await f.grant(failing: sources[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_fact_search", arguments: .object([
            "subject": .string("Ann"), "predicates": .array([.string("lives_in")]), "limit": .integer(2),
        ]))
        let facts = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue, "\(reply)")
        let objects = facts.compactMap { $0.objectValue?["object"]?.stringValue }.sorted()
        #expect(facts.count == 2)
        #expect(objects == ["Lisbon", "Porto"])
        #expect(try await f.readRows() == [try #require(UUID(uuidString: sources[1]))])
    }

    @Test(arguments: ["all", "scorer"])
    func reclassifyFdcSkipsDrawerWhoseAuditFails(_ mode: String) async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_reclassify_fdc", arguments: .object(["mode": .string(mode)]))
        let data = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let changes = try #require(data["changes"]?.arrayValue)
        let ids = changes.compactMap { $0.objectValue?["id"]?.stringValue?.lowercased() }
        #expect(data["scanned"] == .integer(2))
        #expect(!ids.contains(f.ids[0].lowercased()))
        if mode == "all" {
            #expect(ids.contains(f.ids[1].lowercased()))
            #expect(ids.contains(f.ids[2].lowercased()))
        }
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test(.scratchDirectory, arguments: ["moot_reindex", "moot_json_import"])
    func reindexAndImportUnderGrantWriteNoAuditRowAndLiftNoDrawer(_ tool: String) async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        try await f.prepareTranscript()
        try await f.grant(failing: nil)
        let dispatcher = ToolDispatcher(kit: f.kit, handle: f.handle, environment: ["MOOTX01_VAULT": "1"])
        await dispatcher.sensitivityUnlockLedger.grantSecret(now: Date())
        if tool == "moot_reindex" {
            // With the third drawer restricted too, every drawer is restricted, so the derived-signal pass takes none of them.
            try await f.kit.mutate(f.handle, MutateFrame(rowID: f.ids[2], kind: .correctSensitivity(.restricted)), now: now)
            let restricted = try await dispatcher.dispatch(name: tool, arguments: .object([:]))
            #expect(restricted.objectValue?["isError"] == .bool(false), "\(restricted)")
            #expect(restricted.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["maintenance"]?.objectValue?["touched_wing_count"] == .integer(0), "\(restricted)")
        }
        try await f.kit.mutate(f.handle, MutateFrame(rowID: f.ids[2], kind: .correctSensitivity(.elevated)), now: now)
        let url = scratchURL("maintenance-grant", "json")
        try Data(#"{"format_version":1,"name":"maintenance-grant","records":[{"id":"imported","content":"imported ordinary note","event_time":"2026-09-09T00:00:00Z","wing":"imported","room":"notes"}]}"#.utf8).write(to: url)
        let arguments: JSONValue = tool == "moot_json_import" ? .object(["path": .string(url.path)]) : .object([:])
        let reply = try await dispatcher.dispatch(name: tool, arguments: arguments)
        #expect(reply.objectValue?["isError"] == .bool(false), "\(reply)")
        let maintenance = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["maintenance"]?.objectValue, "\(reply)")
        #expect(maintenance["touched_wing_count"] == .integer(1), "\(reply)")
        #expect(try await f.readRows() == [])
    }

    @Test func memoryGetFullOmitsFarEndpointWhoseAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        _ = try await f.link(f.ids[2], f.ids[0])
        let visible = try await f.link(f.ids[2], f.ids[1])
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
            "memory_id": .string(f.ids[2]), "depth": .string("full"),
        ]))
        let rendered = String(describing: reply).lowercased()
        #expect(!rendered.contains(f.ids[0].lowercased()))
        #expect(rendered.contains(visible.lowercased()))
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func memoryGetAuditsInRequestOrder() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        try await f.grant(failing: nil)
        let loaded = try await f.kit.allDrawers(in: f.handle).filter { f.ids.prefix(2).contains($0.id) }
        let requested = Array(loaded.map(\.id).reversed())
        try #require(requested.count == 2)
        let reply = try await f.dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
            "memory_ids": .array(requested.map { .string($0) }), "depth": .string("subject"),
        ]))
        let rows = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue)
        #expect(rows.compactMap { $0.objectValue?["memory_id"]?.stringValue } == requested.map { $0.lowercased() })
        #expect(try await f.readRows() == requested.compactMap(UUID.init(uuidString:)))
    }

    @Test(arguments: [false, true])
    func connectionMapAndProposalsHideTunnelWhoseEndpointAuditFails(_ proposed: Bool) async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        let hidden = try await f.link(f.ids[2], f.ids[0], proposed: proposed)
        let visible = try await f.link(f.ids[2], f.ids[1], proposed: proposed)
        try await f.grant(failing: f.ids[0])
        // Depth 2 walks back through the passing endpoint, so its row is written once across hops.
        let reply = try await f.dispatcher.dispatch(name: proposed ? "moot_connection_proposals" : "moot_connection_map",
            arguments: .object(proposed ? [:] : ["memory_id": .string(f.ids[2]), "depth": .integer(2)]))
        let edges = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["edges"]?.arrayValue, "\(reply)")
        let rendered = String(describing: edges).lowercased()
        #expect(!rendered.contains(hidden.lowercased()))
        #expect(rendered.contains(visible.lowercased()))
        #expect(!String(describing: reply).lowercased().contains(f.ids[0].lowercased()), "\(reply)")
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func factTimelineHidesFactWhoseSourceAuditFails() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        for (index, predicate) in ["hidden", "visible", "normal"].enumerated() {
            _ = try await f.kit.captureKGFact(f.handle, subject: "Ceres", predicate: predicate,
                object: "asteroid", sourceDrawerID: f.ids[index], addedBy: "test", now: Date())
        }
        try await f.grant(failing: f.ids[0])
        let reply = try await f.dispatcher.dispatch(name: "moot_fact_timeline", arguments: .object(["subject": .string("Ceres")]))
        let facts = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue, "\(reply)")
        #expect(facts.compactMap { $0.objectValue?["predicate"]?.stringValue }.sorted() == ["normal", "visible"])
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }

    @Test func fileFactRefusesSourceWhoseAuditFailsAndWritesNothing() async throws {
        let f = try await ReadUnderGrantFixture.open()
        defer { Task { try? await f.kit.close(f.handle) } }
        try await f.grant(failing: f.ids[0])
        var codes: [String?] = []
        for id in f.ids.prefix(2) {
            let reply = try await f.dispatcher.dispatch(name: "moot_file_fact", arguments: .object([
                "subject": .string("Ceres"), "predicate": .string("filed"), "object": .string("asteroid"),
                "source_memory_id": .string(id),
            ]))
            codes.append(reply.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue)
        }
        #expect(codes == ["source_unavailable", nil])
        #expect(try await f.kit.recallKGFactTimeline(f.handle, entity: "Ceres").map(\.sourceDrawerID) == [f.ids[1]])
        #expect(try await f.readRows() == [try #require(UUID(uuidString: f.ids[1]))])
    }
}
