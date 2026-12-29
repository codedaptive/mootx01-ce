// AriaV2MemoryGraphDispatchCoverageTests.swift: the suite, its harness, and the
// moot_link_memories dispatch tests.

import Foundation
import GeniusLocusKit
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

// MARK: - Coverage: moot_link_memories, moot_move_memory, moot_update_memory,
// moot_erase_memory, moot_recall_connected, moot_recall_distilled, and moot_federated_recall.
// Each test calls ToolDispatcher.dispatch with the literal operation
// name and asserts a value from the returned payload that would change if the handler
// were replaced with a no-op stub.

@Suite("ARIA v2 memory, graph and recall dispatch coverage", .serialized)
struct AriaV2MemoryGraphDispatchCoverageTests {

    // MARK: - Harness

    // Pinned environment prevents BenchClock from reading the process environment,
    // giving deterministic now() inside the dispatcher across all test invocations.
    private static let pinnedEnvironment = [BenchClock.envKey: "2026-09-08T00:00:00Z"]

    /// Builds a single-estate dispatcher backed by InMemoryStorage.
    /// The dispatcher has no registered peers, so `federationSources` is empty —
    /// moot_federated_recall will reach the lower and throw noAuthorizedFederationSource.
    func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-memory-graph-coverage")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (
            ToolDispatcher(
                kit: kit,
                handle: handle,
                environment: Self.pinnedEnvironment),
            kit,
            handle)
    }

    /// Files a memory through the dispatcher and returns its UUID string.
    /// The return value is the canonical lowercase UUID from structuredContent.data.memory_id.
    func fileMemory(
        _ dispatcher: ToolDispatcher,
        content: String,
        subject: String,
        location: String = "Coverage Inbox"
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(subject),
                "location": .string(location),
            ]))
        let memoryID = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue,
            "moot_file_memory must return structuredContent.data.memory_id")
        _ = try #require(UUID(uuidString: memoryID), "memory_id must be a valid UUID, got: \(memoryID)")
        return memoryID
    }

    /// Returns structuredContent.data as a dictionary, or fails the test.
    func requireData(
        _ result: JSONValue,
        operation: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) throws -> [String: JSONValue] {
        try #require(
            result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue,
            "\(operation) must return structuredContent.data",
            sourceLocation: sourceLocation)
    }

    // MARK: - moot_link_memories

    /// Files two memories and links them through the production dispatcher. Asserts
    /// tunnel_id is a valid UUID — a no-op stub cannot produce a real tunnel UUID
    /// because it has no estate access.
    @Test func linkMemoriesDispatchRoundTripReturnsTunnelID() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        #expect(await kit.mountState(for: handle) == .mounted,
                "selected v2 tunnel filing requires a mounted estate")

        let fromID = try await fileMemory(dispatcher, content: "Link source memory for coverage.", subject: "Link source")
        let toID = try await fileMemory(dispatcher, content: "Link target memory for coverage.", subject: "Link target")

        let result = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID),
                "to_id": .string(toID),
                "relationship": .string("relates"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "link must succeed; got: \(result)")
        let d = try requireData(result, operation: "moot_link_memories")
        // tunnel_id is a real UUID created by the estate lower — a stub has no path to
        // produce a valid UUID here, making this the discriminating assertion.
        #expect(UUID(uuidString: d["tunnel_id"]?.stringValue ?? "") != nil,
                "tunnel_id must be a valid UUID; got data: \(d)")
        #expect(d["from_id"] == nil)
        #expect(d["to_id"] == nil)
        #expect(d["kind"] == nil)
        #expect(d["lifecycle"] == .string("active"))
    }

    @Test func quiescedSelectedLinkDoesNotCaptureTunnel() async throws {
        let (kit, handle, reopen) = try await makeMemoryTestEstate(
            ownerIdentifier: "aria-v2-memory-graph-coverage", now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: Self.pinnedEnvironment)

        let fromID = try await fileMemory(dispatcher, content: "Quiesced source.", subject: "Quiesced source")
        let toID = try await fileMemory(dispatcher, content: "Quiesced target.", subject: "Quiesced target")
        let tunnelsBefore = try await kit.allTunnels(in: handle)
        try await kit.quiesce(handle)
        #expect(await kit.mountState(for: handle) == .quiesced)

        let result = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID),
                "to_id": .string(toID),
                "relationship": .string("relates"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(true),
                "quiesced selected link must be refused")
        let reopened = try await reopen()
        #expect(try await kit.allTunnels(in: reopened).map(\.id) == tunnelsBefore.map(\.id),
                "a quiesced selected link must not reach tunnel storage")
        try await kit.close(reopened)
    }

    /// Missing required argument throws JSONRPCError before reaching the estate.
    @Test func linkMemoriesMissingToIDThrowsInvalidParams() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_link_memories",
                arguments: .object([
                    "from_id": .string(UUID().uuidString),
                    "relationship": .string("relates"),
                ]))
            Issue.record("missing to_id must throw JSONRPCError invalidParams")
        } catch is JSONRPCError {
            // Expected: -32602 invalidParams from the decoder
        }
    }
}
