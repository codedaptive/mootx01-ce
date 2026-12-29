// AriaV2MemoryGraphDispatchCoverageTests+MoveAndUpdate.swift: moot_move_memory and
// moot_update_memory dispatch round trips and refusals.

import Foundation
import GeniusLocusKit
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

extension AriaV2MemoryGraphDispatchCoverageTests {

    // MARK: - moot_move_memory

    /// Files and moves a memory through the production dispatcher without echoing arguments.
    @Test func moveMemoryDispatchRoundTripReturnsPlacement() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let memoryID = try await fileMemory(
            dispatcher,
            content: "Move coverage seed memory.",
            subject: "Move coverage seed")

        let result = try await dispatcher.dispatch(
            name: "moot_move_memory",
            arguments: .object([
                "memory_id": .string(memoryID),
                "wing": .string("CoverageWing"),
                "room": .string("DestinationRoom"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "move must succeed; got: \(result)")
        let d = try requireData(result, operation: "moot_move_memory")
        #expect(d.isEmpty, "move confirmation must not echo its arguments: \(d)")
        let moved = try #require(try await kit.drawerById(in: handle, rowID: memoryID))
        let names = try await kit.resolveNodeNames(handle, parentNodeIds: [moved.parentNodeId])
        #expect(names[moved.parentNodeId]?.wing == "CoverageWing")
        #expect(names[moved.parentNodeId]?.room == "DestinationRoom")
    }

    /// An unknown memory_id yields an isError=true refusal (not a throw), because
    /// the dispatcher reached the handler and the estate reported the memory absent.
    @Test func moveMemoryUnknownIDYieldsRefusal() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let result = try await dispatcher.dispatch(
            name: "moot_move_memory",
            arguments: .object([
                "memory_id": .string(UUID().uuidString.lowercased()),
                "wing": .string("SomeWing"),
                "room": .string("SomeRoom"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(true),
                "unknown memory_id must yield isError=true refusal; got: \(result)")
    }

    // MARK: - moot_update_memory

    /// Files a memory and confirms it through the production dispatcher without echoing arguments.
    @Test func updateMemoryDispatchRoundTripReturnsMutationField() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let memoryID = try await fileMemory(
            dispatcher,
            content: "Update coverage seed memory.",
            subject: "Update coverage seed")

        let result = try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(memoryID),
                "mutation": .string("confirm"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "update must succeed; got: \(result)")
        let d = try requireData(result, operation: "moot_update_memory")
        #expect(d.isEmpty, "update confirmation must not echo its arguments: \(d)")
    }

    /// An unsupported mutation name throws JSONRPCError invalidParams at the decoder,
    /// before the estate is reached.
    @Test func updateMemoryUnsupportedMutationThrowsInvalidParams() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_update_memory",
                arguments: .object([
                    "memory_id": .string(UUID().uuidString),
                    "mutation": .string("not_a_real_mutation_verb"),
                ]))
            Issue.record("unsupported mutation must throw JSONRPCError invalidParams")
        } catch is JSONRPCError {
            // Expected: -32602 invalidParams
        }
    }
}
