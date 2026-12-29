// AriaV2DiagnosticsDispatchCoverageTests+ReviewTunnel.swift: moot_review_tunnel dispatch refusals
// (an unknown tunnel, and endorse by the stdio caller).

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

extension AriaV2DiagnosticsDispatchCoverageTests {

    // MARK: - moot_review_tunnel

    /// Proves the review_tunnel dispatch route is wired by calling it with a
    /// tunnel_id that does not exist.  The lower layer catches the look-up
    /// failure and returns a structured refusal (isError == true) rather than
    /// throwing, so the test validates both the dispatch path and the refusal
    /// code.
    @Test("moot_review_tunnel dispatch path returns a mutation_unavailable refusal for an unknown tunnel")
    func reviewTunnelDispatchYieldsStructuredRefusalForUnknownTunnel() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // A UUID that has never been registered as a tunnel.  The review handler
        // catches the lower-kit error and wraps it in the unavailable refusal.
        let result = try await dispatcher.dispatch(name: "moot_review_tunnel", arguments: .object([
            "tunnel_id": .string(UUID().uuidString),
            "decision": .string("endorse"),
        ]))
        // A stub returning empty success would have isError == false.
        #expect(result.objectValue?["isError"] == .bool(true))
        // The specific error code distinguishes this from a generic failure.
        let code = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["error"]?
                .objectValue?["code"]?.stringValue)
        #expect(code == "mutation_unavailable")
    }

    /// `endorse` on the link the same stdio caller just filed (an active edge;
    /// only proposed edges take endorsements) is refused, and the refusal is the
    /// `mutation_unavailable` envelope with the fixed message — the same
    /// envelope an unknown tunnel gets, so neither case can be told from the
    /// other. This is the release-qualification catalog call.
    @Test("moot_review_tunnel endorse by the stdio caller is a mutation_unavailable refusal")
    func reviewTunnelEndorseByStdioCallerIsMutationUnavailable() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let a = try await kit.capture(handle, CaptureFrame(
            content: "endorse source node", channel: .typed, room: "connectivity",
            latticeAnchor: .udc("004"), addedBy: "dispatch-coverage",
            embeddingModelID: "test-model-v1", subject: "endorse-src"), now: fixtureCaptureInstant)
        let b = try await kit.capture(handle, CaptureFrame(
            content: "endorse target node", channel: .typed, room: "connectivity",
            latticeAnchor: .udc("004"), addedBy: "dispatch-coverage",
            embeddingModelID: "test-model-v1", subject: "endorse-tgt"), now: fixtureCaptureInstant)
        let link = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object([
            "from_id": .string(a.id), "to_id": .string(b.id), "relationship": .string("supports"),
        ]))
        let tunnelID = try #require(data(link)?["tunnel_id"]?.stringValue)
        let result = try await dispatcher.dispatch(name: "moot_review_tunnel", arguments: .object([
            "tunnel_id": .string(tunnelID), "decision": .string("endorse"),
        ]))
        #expect(result.objectValue?["isError"] == .bool(true), "endorse must be refused; got: \(result)")
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("mutation_unavailable"))
        #expect(error["message"] == .string("The requested mutation is unavailable in the selected estate."))
        #expect(error["retryable"] == .bool(false))
    }
}
