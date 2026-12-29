import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 real knowledge and connection lower contracts")
struct AriaV2KnowledgeJournalLowerContractTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func knowledgeJournalLowerProjectsSourceMetadataAndRetiresSupersededFact() async throws {
        let h = try await fixture()
        defer { Task { try? await h.kit.close(h.handle) } }
        let source = try await capture("Jacke works at Kohler.", in: h)
        let backend = AriaV2GeniusLocusKnowledgeJournalBackend(kit: h.kit, handle: h.handle)
        let context = context(h.handle, at: now.addingTimeInterval(60))
        let sourced = try await backend.fileFact(.init(arguments: .object([
            "subject": .string("Jacke"), "predicate": .string("works at"), "object": .string("Kohler"),
            "source_memory_id": .string(source.id),
        ])), context: context)
        #expect(sourced.sourceMemoryID == UUID(uuidString: source.id))
        #expect(sourced.sourceState == "active")
        #expect(sourced.sourceFiledAt == now)
        #expect(sourced.sourceEventTime == now.addingTimeInterval(-3_600))
        #expect(sourced.eventTime == now.addingTimeInterval(60))
        #expect(sourced.sourceSupersededBy == [])
        let unanchored = try await backend.fileFact(.init(arguments: .object([
            "subject": .string("Jacke"), "predicate": .string("likes"), "object": .string("coffee"),
        ])), context: context)
        #expect(unanchored.sourceMemoryID == nil)
        #expect(unanchored.sourceState == nil)
        #expect(unanchored.sourceFiledAt == nil)
        #expect(unanchored.sourceEventTime == nil)
        #expect(unanchored.sourceSupersededBy == nil)

        try await h.kit.mutate(h.handle, .init(rowID: source.id, kind: .supersede), now: now)
        let successor = try await capture("Jacke works at Acme.", in: h)
        _ = try await h.kit.captureTunnel(h.handle, .init(
            sourceWing: "Contract Wing", sourceRoom: "Contract Room",
            targetWing: "Contract Wing", targetRoom: "Contract Room", label: "supersedes", addedBy: "test",
            sourceDrawerId: successor.id, targetDrawerId: source.id, kind: .supersedes), now: now)
        let read = try await backend.factSearch(.init(arguments: .object([:])), context: context)
        let historical = try #require(read.first { $0.factID == sourced.factID })
        #expect(historical.state == "active")
        #expect(historical.sourceState == "superseded")
        #expect(historical.sourceSupersededBy == [try #require(UUID(uuidString: successor.id))])
        #expect(historical.sourceFiledAt == sourced.sourceFiledAt)
        #expect(historical.sourceEventTime == sourced.sourceEventTime)

        try await backend.retireFact(.init(arguments: .object([
            "fact_id": .string(sourced.factID.uuidString), "reason": .string("explicit correction"),
        ])), context: context)
        #expect(try await backend.factSearch(.init(arguments: .object([:])), context: context).map(\.factID)
                == [unanchored.factID])
        let timeline = try await backend.factTimeline(.init(arguments: .object([
            "subject": .string("Jacke"),
        ])), context: context)
        let retired = try #require(timeline.first { $0.factID == sourced.factID })
        #expect(retired.state == "withdrawn")
        #expect(retired.sourceState == "superseded")
        #expect(retired.sourceMemoryID == sourced.sourceMemoryID)
        #expect(retired.sourceSupersededBy == historical.sourceSupersededBy)
    }

    @Test func hiddenSourceFactCannotBeRetiredAndStaysActive() async throws {
        let h = try await fixture()
        defer { Task { try? await h.kit.close(h.handle) } }
        let source = try await capture("Jacke works at Kohler.", in: h)
        let backend = AriaV2GeniusLocusKnowledgeJournalBackend(kit: h.kit, handle: h.handle)
        let context = context(h.handle, at: now)
        let fact = try await backend.fileFact(.init(arguments: .object([
            "subject": .string("Jacke"), "predicate": .string("works at"), "object": .string("Kohler"),
            "source_memory_id": .string(source.id),
        ])), context: context)
        try await h.kit.mutate(h.handle, .init(rowID: source.id, kind: .correctSensitivity(.restricted)), now: now)
        #expect(try await backend.factSearch(.init(arguments: .object([:])), context: context).isEmpty)
        do {
            try await backend.retireFact(.init(arguments: .object([
                "fact_id": .string(fact.factID.uuidString), "reason": .string("hidden source"),
            ])), context: context)
            Issue.record("a hidden source must not permit retirement of its fact")
        } catch let error as JSONRPCError {
            #expect(error.data?.objectValue?["code"] == .string("fact_unavailable"))
            #expect(error.message == "The target fact is not available to this caller.")
        }
        let stored = try #require(try await h.kit.recallKGFacts(h.handle).first {
            UUID(uuidString: $0.id) == fact.factID
        })
        #expect(stored.state == .active)
    }

    @Test func knowledgeJournalRefusalsThroughTheDispatcher() async throws {
        let h = try await fixture()
        defer { Task { try? await h.kit.close(h.handle) } }
        let dispatcher = ToolDispatcher(kit: h.kit, handle: h.handle, serverIdentity: "test")
        let source = try await capture("Jacke works at Kohler.", in: h)
        let restricted = try await capture("Jacke works at Acme.", sensitivity: .restricted, in: h)
        let filed = try await dispatcher.dispatch(name: "moot_file_fact", arguments: .object([
            "subject": .string("Jacke"), "predicate": .string("works at"), "object": .string("Kohler"),
            "source_memory_id": .string(source.id),
        ]))
        #expect(filed.objectValue?["isError"] == .bool(false))
        let factID = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["fact_id"]?.stringValue)
        try await h.kit.mutate(h.handle, .init(rowID: source.id, kind: .correctSensitivity(.restricted)), now: now)
        let foreign = JSONValue.string("ffffffff-ffff-4fff-8fff-ffffffffffff")
        let notAvailable = "The requested estate is not available to this caller."
        let unavailable = "The requested estate is unavailable."
        let calls: [(String, [String: JSONValue], String, String)] = [
            ("moot_retire_fact", ["fact_id": .string(factID)], "invalid_argument",
             "The target fact is not available to this caller."),
            ("moot_file_fact", ["subject": .string("Jacke"), "predicate": .string("works at"),
                "object": .string("Acme"), "source_memory_id": .string(restricted.id)],
             "source_unavailable", "The supplied source memory is not available to this caller."),
            ("moot_file_fact", ["subject": .string("Jacke"), "predicate": .string("works at"),
                "object": .string("Acme"), "source_memory_id": foreign],
             "source_unavailable", "The supplied source memory is not available to this caller."),
            ("moot_connection_search", ["memory_id": .string(source.id), "estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_connection_map", ["memory_id": .string(source.id), "estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_connection_proposals", ["estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_file_fact", ["subject": .string("Jacke"), "predicate": .string("likes"),
                "object": .string("tea"), "estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_retire_fact", ["fact_id": .string(factID), "estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_write_journal", ["content": .string("note"), "estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_read_journal", ["estate_id": foreign], "invalid_argument", notAvailable),
            ("moot_fact_search", ["subject": .string("Jacke"), "estate_id": foreign], "invalid_argument", unavailable),
            ("moot_fact_timeline", ["subject": .string("Jacke"), "estate_id": foreign], "invalid_argument", unavailable),
        ]
        for (tool, arguments, code, message) in calls {
            let result = try await dispatcher.dispatch(name: tool, arguments: .object(arguments))
            #expect(result.objectValue?["isError"] == .bool(true), "\(tool)")
            let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
            #expect(error["code"] == .string(code), "\(tool)")
            #expect(error["message"] == .string(message), "\(tool)")
            #expect(error["retryable"] == .bool(false), "\(tool)")
        }
        #expect(try await h.kit.recallKGFacts(h.handle).count == 1,
                "refused filings must not add facts and refused retirement must leave the fact active")
    }

    @Test func connectionSearchOmitsHiddenEndpointsOrdersByTunnelIDAndLimitsAfterFiltering() async throws {
        let h = try await fixture()
        defer { Task { try? await h.kit.close(h.handle) } }
        let anchor = try await capture("connection anchor", in: h)
        let visible = try await capture("visible endpoint", in: h)
        let hidden = try await capture("hidden endpoint", in: h)
        let ids = (1...5).map { String(format: "00000000-0000-4000-8000-%012d", $0) }
        let missing = "ffffffff-ffff-4fff-8fff-ffffffffffff"
        for (index, target) in [(4, visible.id), (0, missing), (3, visible.id), (1, hidden.id), (2, visible.id)] {
            _ = try await h.estate.addTunnelAudited(Tunnel(
                id: ids[index], sourceWing: "Contract Wing", sourceRoom: "Contract Room", sourceDrawerId: anchor.id,
                targetWing: "Contract Wing", targetRoom: "Contract Room", targetDrawerId: target,
                label: "contract-link", kind: .references, adjectiveBitmap: 0,
                operationalBitmap: Int64(TunnelLifecycle.active.rawValue) << 3, provenanceBitmap: 0,
                addedBy: "test", filedAt: now, tombstonedAt: nil, removedByBatch: nil, orderKey: nil),
                changedBy: "test", now: now)
        }
        // Keep the edge normal while hiding its endpoint, so the endpoint gate
        // rather than the edge's own sensitivity must suppress this connection.
        #expect(try await h.storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .int(
                (hidden.adjectiveBitmap & ~Int64(0x3f << 6)) | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6))],
            where: .eq(Column(table: "drawers", name: "id"), .text(hidden.id))) == 1)
        let backend = AriaV2GeniusLocusKnowledgeJournalBackend(kit: h.kit, handle: h.handle)
        func search(limit: Int64) async throws -> [AriaV2KnowledgeTunnel] {
            try await backend.connectionSearch(.init(arguments: .object([
                "memory_id": .string(anchor.id), "direction": .string("outgoing"),
                "relationship": .string("contract-link"), "limit": .integer(limit),
            ])), context: context(h.handle, at: now))
        }
        #expect(try await search(limit: 500).map { $0.tunnelID.uuidString.lowercased() } == Array(ids.dropFirst(2)))
        #expect(try await search(limit: 2).map { $0.tunnelID.uuidString.lowercased() } == [ids[2], ids[3]])
    }

    @Test func connectionProposalsFilterVisibilityLifecycleAndLimitAfterOrdering() async throws {
        let h = try await fixture()
        let anchor = try await capture("anchor", in: h)
        let visible = try await capture("visible", in: h)
        let hidden = try await capture("hidden", in: h)
        let ids = (1...9).map { String(format: "00000000-0000-4000-8000-%012d", $0) }
        let rows: [(Int, TunnelKind, TunnelLifecycle, String, Int64, Date?)] = [
            (7, .blocks, .proposed, visible.id, 0, nil),
            (8, .references, .proposed, visible.id, 0, now),
            (0, .references, .active, visible.id, 0, nil),
            (1, .references, .proposed, hidden.id, 0, nil),
            (2, .references, .withdrawn, visible.id, 0, nil),
            (3, .references, .superseded, visible.id, 0, nil),
            (4, .references, .proposed, visible.id, Int64(AdjectiveSensitivity.restricted.rawValue) << 6, nil),
            (5, .references, .proposed, visible.id, 0, nil),
            (6, .contradicts, .proposed, visible.id, 0, nil),
        ]
        for (index, kind, lifecycle, target, sensitivity, tombstone) in rows {
            _ = try await h.estate.addTunnelAudited(Tunnel(
                id: ids[index], sourceWing: "Contract Wing", sourceRoom: "Contract Room", sourceDrawerId: anchor.id,
                targetWing: "Contract Wing", targetRoom: "Contract Room", targetDrawerId: target,
                label: "proposal", kind: kind, adjectiveBitmap: sensitivity,
                operationalBitmap: Int64(lifecycle.rawValue) << 3, provenanceBitmap: 0,
                addedBy: "test", filedAt: now, tombstonedAt: tombstone, removedByBatch: nil, orderKey: nil),
                changedBy: "test", now: now)
        }
        #expect(try await h.storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .int(
                (hidden.adjectiveBitmap & ~Int64(0x3f << 6)) | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6))],
            where: .eq(Column(table: "drawers", name: "id"), .text(hidden.id))) == 1)
        let backend = AriaV2GeniusLocusKnowledgeJournalBackend(kit: h.kit, handle: h.handle)
        let result = try await backend.connectionProposals(.init(arguments: .object(["limit": .integer(2)])),
                                                            context: context(h.handle, at: now))
        #expect(result.map { $0.tunnelID.uuidString.lowercased() } == [ids[5], ids[6]])
        #expect(result.map(\.lifecycle) == ["proposed", "proposed"])
        #expect(result.map(\.kind) == ["references", "contradicts"])
        let dispatcher = ToolDispatcher(kit: h.kit, handle: h.handle, serverIdentity: "test")
        let reply = try await dispatcher.dispatch(name: "moot_connection_proposals", arguments: .object([:]))
        #expect(reply.objectValue?["isError"] == .bool(false))
        #expect(reply.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Found 3 proposed connections."))
        #expect(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["edges"]?.arrayValue?.count == 3)
        try await h.kit.close(h.handle)
    }

    @Test func connectionProposalsIncludesEveryTunnelKind() async throws {
        let h = try await fixture()
        let kinds: [TunnelKind] = [.supersedes, .references, .blocks, .validates, .contradicts,
                                   .derivesFrom, .covers, .elaborates, .respondsTo, .parent]
        for (index, kind) in kinds.enumerated() {
            _ = try await h.estate.addTunnelAudited(Tunnel(
                id: String(format: "00000000-0000-4000-8000-%012d", index + 1),
                sourceWing: "Contract Wing", sourceRoom: "Contract Room", sourceDrawerId: nil,
                targetWing: "Contract Wing", targetRoom: "Contract Room", targetDrawerId: nil,
                label: "proposal", kind: kind, adjectiveBitmap: 0,
                operationalBitmap: Int64(TunnelLifecycle.proposed.rawValue) << 3, provenanceBitmap: 0,
                addedBy: "test", filedAt: now, tombstonedAt: nil, removedByBatch: nil, orderKey: nil),
                changedBy: "test", now: now)
        }
        let backend = AriaV2GeniusLocusKnowledgeJournalBackend(kit: h.kit, handle: h.handle)
        let result = try await backend.connectionProposals(.init(arguments: .object([:])), context: context(h.handle, at: now))
        #expect(result.map(\.kind) == ["supersedes", "references", "blocks", "validates", "contradicts",
                                      "derivesFrom", "covers", "elaborates", "respondsTo", "parent"])
        try await h.kit.close(h.handle)
    }

    private struct Harness {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let estate: LocusKit.Estate
        let storage: InMemoryStorage
    }

    private func fixture() async throws -> Harness {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "knowledge-lower-contract")
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return Harness(kit: kit, handle: handle, estate: estate, storage: storage)
    }

    private func capture(
        _ content: String, sensitivity: AdjectiveSensitivity = .normal, in h: Harness
    ) async throws -> Drawer {
        try await h.kit.capture(h.handle, CaptureFrame(
            content: content, channel: .typed, room: "Contract Room", latticeAnchor: .udc("000"),
            addedBy: "test", embeddingModelID: "test", sensitivity: sensitivity,
            eventTime: now.addingTimeInterval(-3_600), wing: "Contract Wing"), now: now)
    }

    private func context(_ handle: EstateHandle, at instant: Date) -> AriaV2MemoryOperationContext {
        .init(estateID: handle.estateUUID, callerID: "test", serverIdentity: "test", now: { instant })
    }
}
