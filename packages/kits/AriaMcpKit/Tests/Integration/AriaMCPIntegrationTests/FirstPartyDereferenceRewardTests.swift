import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import AriaMCP

@Suite struct FirstPartyDereferenceRewardTests {
    private static let observation = "reward trace singular observation"

    /// The estate after one search surfaced its drawer, with one unused recall trace on that drawer.
    private func surfaced(posture: EstatePosture = .live) async throws -> (FirstPartyEstateFixture, traceID: String) {
        let f = try await FirstPartyEstateFixture.open(owner: "reward-tests", posture: posture, content: Self.observation)
        let search = try await f.provider.dispatchFirstPartyProviderTool(name: "moot_memory_search", arguments: .object([
            "query": .string(Self.observation),
        ]), context: f.call)
        #expect(search.objectValue?["isError"] == .bool(false))
        let rows = try #require(search.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        try #require(rows.contains { $0.objectValue?["memory_id"]?.stringValue?.lowercased() == f.drawerIDs[0].lowercased() })
        let trace = RecallTraceItem(target: f.drawerIDs[0], recalledAt: Date())
        let estate = try await f.kit.estate(for: f.handle)
        try await estate.insertRecallTraces([trace], now: trace.recalledAt)
        let stored = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        #expect(try #require(stored.first { $0.id == trace.id }).used == false)
        return (f, trace.id)
    }

    @Test func trustedUserAcceptOfProposal_isAccepted_recordsOne() async throws {
        let (f, traceID) = try await surfaced()
        let original = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.drawerIDs[0]))
        let bitmap = (original.adjectiveBitmap & ~(Int64(63) | (Int64(63) << 18)))
            | Int64(State.active.rawValue) | (Int64(Trust.proposed.rawValue) << 18)
        try await f.storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(f.drawerIDs[0])))
        }
        let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.drawerIDs[0]))
        #expect(before.state == .active)
        #expect(before.trust == .proposed)
        let result = try await f.provider.dispatchFirstPartyProviderTool(name: "moot_update_memory", arguments: .object([
            "memory_id": .string(f.drawerIDs[0]), "mutation": .string("accept"),
        ]), context: f.call)
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))
        #expect(try await f.kit.drawerById(in: f.handle, rowID: f.drawerIDs[0])?.state == .accepted)
        let traces = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        #expect(try #require(traces.first { $0.id == traceID }).used == true)
    }

    @Test func firstPartyMemoryGetAfterSearch_frozen_recordsNone() async throws {
        let (f, traceID) = try await surfaced(posture: .frozen)
        let result = try await f.provider.dispatchFirstPartyProviderTool(name: "moot_memory_get", arguments: .object([
            "memory_id": .string(f.drawerIDs[0]),
        ]), context: f.call)
        #expect(result.objectValue?["isError"] == .bool(false))
        let traces = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        #expect(try #require(traces.first { $0.id == traceID }).used == false)
    }

    @Test func firstPartyMemoryGetAfterSearch_recordsOne() async throws {
        let (f, traceID) = try await surfaced()
        let result = try await f.provider.dispatchFirstPartyProviderTool(name: "moot_memory_get", arguments: .object([
            "memory_id": .string(f.drawerIDs[0]),
        ]), context: f.call)
        #expect(result.objectValue?["isError"] == .bool(false))
        let traces = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        #expect(try #require(traces.first { $0.id == traceID }).used == true)
    }
}
