// AriaV2MemoryGraphDispatchCoverageTests+Recall.swift: moot_recall_connected,
// moot_recall_distilled and moot_federated_recall dispatch.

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

    // MARK: - moot_recall_connected

    /// Files a seed memory and dispatches moot_recall_connected. Asserts the results
    /// key is an array in structuredContent.data — a no-op stub returning an empty
    /// success has no results key, making this the discriminating assertion.
    @Test func recallConnectedDispatchProducesTypedResultsArray() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await fileMemory(
            dispatcher,
            content: "Seed memory for connected recall coverage test.",
            subject: "Connected recall seed")

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("connected recall coverage"),
                "limit": .integer(5),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "recall_connected must succeed; got: \(result)")
        let d = try requireData(result, operation: "moot_recall_connected")
        // results is the typed S1 projection array from structuredS1. Its presence
        // proves the lens handler ran; a stub returning {} has no results key.
        let _ = try #require(d["results"]?.arrayValue,
                             "results must be an array in structuredContent.data")
        // effect:read confirms the meta envelope was constructed by the real handler.
        #expect(
            result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"),
            "recall_connected effect must be read")
    }

    // MARK: - moot_recall_distilled

    // The operation executes unconditionally (ARIA_MCP_SPEC §8.6),
    // with no ACK argument. The error path here tests a missing required "query"
    // argument.

    /// Files a seed memory and dispatches moot_recall_distilled without an ACK token
    /// (none is required). Asserts the results key is an array in
    /// structuredContent.data — the discriminating assertion against a no-op stub.
    @Test func recallDistilledDispatchProducesTypedResultsArray() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await fileMemory(
            dispatcher,
            content: "Seed memory for distilled recall coverage test.",
            subject: "Distilled recall seed")

        // No ACK argument; the operation needs none.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object([
                "query": .string("distilled recall coverage"),
                "limit": .integer(5),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "recall_distilled must succeed without ACK since COMPOSER-02B; got: \(result)")
        let d = try requireData(result, operation: "moot_recall_distilled")
        let _ = try #require(d["results"]?.arrayValue,
                             "results must be an array in structuredContent.data")
        #expect(
            result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"),
            "recall_distilled effect must be read")
    }

    /// Missing required "query" throws JSONRPCError invalidParams at the decoder.
    @Test func recallDistilledMissingQueryThrowsInvalidParams() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_recall_distilled",
                arguments: .object([:]))
            Issue.record("missing query must throw JSONRPCError invalidParams")
        } catch is JSONRPCError {
            // Expected: -32602 invalidParams
        }
    }

    // MARK: - moot_federated_recall

    /// Dispatches moot_federated_recall against a single-estate dispatcher with no
    /// peer grants. The operation reaches the federation lower, which throws
    /// noAuthorizedFederationSource; AriaV2Orchestration answers with the typed
    /// operational refusal "orchestration_unavailable" and its fixed message. The
    /// refusal proves the production dispatch path was reached — a stub that
    /// short-circuits would
    /// not produce structuredContent.error with this code.
    @Test func federatedRecallNoPeerGrantsProducesOrchestrationUnavailableRefusal() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([:]))
        // isError=true — refusal, not a JSON-RPC protocol throw.
        #expect(result.objectValue?["isError"] == .bool(true),
                "single-estate federated_recall must produce isError=true; got: \(result)")
        let errorObj = try requireError(result, operation: "moot_federated_recall")
        // The typed orchestration refusal: the lower's own error description
        // (noAuthorizedFederationSource) must not reach the wire. A stub
        // short-circuiting before the lower would not produce
        // structuredContent.error at all.
        #expect(errorObj["code"] == .string("orchestration_unavailable"),
                "error code must be orchestration_unavailable; got error: \(errorObj)")
        #expect(errorObj["message"] == .string("The selected typed orchestration operation is unavailable."),
                "error message must be the fixed orchestration refusal; got error: \(errorObj)")
        #expect(errorObj["retryable"] == .bool(true))
    }

    /// Returns structuredContent.error as a dictionary, or fails the test.
    private func requireError(
        _ result: JSONValue,
        operation: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) throws -> [String: JSONValue] {
        try #require(
            result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue,
            "\(operation) must return structuredContent.error",
            sourceLocation: sourceLocation)
    }
}
