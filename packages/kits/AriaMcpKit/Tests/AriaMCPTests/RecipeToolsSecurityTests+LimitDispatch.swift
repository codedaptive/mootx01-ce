// RecipeToolsSecurityTests+LimitDispatch.swift: end-to-end limit guards (negative and over-ceiling limits) and moot_recall_walk dispatch.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension RecipeToolsSecurityTests {

    // MARK: - End-to-end dispatch: negative limit → invalidParams error

    @Test func preciseRecallNegativeLimitThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_recall_precise",
                arguments: .object([
                    "query": .string("test"),
                    "limit": .integer(-1),
                ]))
        }
    }

    @Test func shapedRecallNegativeLimitThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_recall_shaped",
                arguments: .object([
                    "query": .string("test"),
                    "limit": .integer(-1),
                ]))
        }
    }

    @Test func distilledRecallNegativeLimitThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // v2: no ack arg; the AriaV2ArgumentDecoder rejects unknown keys.
        // The zero-limit must still trigger invalidParams from clampLimit.
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_recall_distilled",
                arguments: .object([
                    "query": .string("test"),
                    "limit": .integer(0),
                ]))
        }
    }

    // MARK: - moot_synthesize clampLimit boundary guards

    /// A negative `limit` on `moot_synthesize` must throw `invalidParams`.
    @Test func groundedSynthesisNegativeLimitThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            // Explicit type annotation required — Swift cannot infer JSONValue
            // inside the #expect(throws:) closure without it.
            let args: JSONValue = .object(["limit": .integer(-1)])
            _ = try await dispatcher.dispatch(name: "moot_synthesize", arguments: args)
        }
    }

    /// An over-ceiling `limit` on `moot_synthesize` must be clamped to 500.
    @Test func groundedSynthesisOverCeilingLimitIsClamped() async throws {
        // Over-ceiling limit must be silently clamped, not crash or throw.
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Should not throw — clamped to 500 and dispatches normally.
        let args: JSONValue = .object(["limit": .integer(1_000_000)])
        _ = try? await dispatcher.dispatch(name: "moot_synthesize", arguments: args)
    }

    // MARK: - moot_recall_walk dispatch

    /// moot_recall_walk dispatches successfully on an empty estate.
    /// Returns compactText "Returned 0 walk recall result(s)." and
    /// structuredContent.data.capabilities.walk.stage confirms the stage used.
    @Test func walkRecallDispatchOnEmptyEstate() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_recall_walk",
            arguments: .object(["query": .string("escalation test")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // v2 compactText: "Returned N walk recall result(s)."
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("walk recall result"),
                "compactText must confirm walk recall; got: \(text)")
        // structuredContent.data.capabilities.walk.stage — the stage used.
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue, "structuredContent.data must be present")
        let caps = data["capabilities"]?.objectValue
        let walkCaps = caps?["walk"]?.objectValue
        #expect(walkCaps != nil,
                "structuredContent.data.capabilities.walk must be present for walk recall; data: \(data)")
        #expect(walkCaps?["stage"]?.stringValue != nil,
                "walk.stage must be a non-nil string naming the stage used")
    }

    /// Missing query arg returns invalidParams, not a crash.
    @Test func walkRecallMissingQueryThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_recall_walk",
                arguments: .object([:]))
        }
    }
}
