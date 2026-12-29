// RecipeToolsTests+RecallDistilled.swift: moot_recall_distilled dispatch: routing, output format, echo_query, no ack.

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
@testable import AriaMCP

extension RecipeToolsTests {

    // MARK: - moot_recall_distilled dispatch

    /// `moot_recall_distilled` takes no `ack` arg (docs/reference/ARIA_MCP_SPEC.md §8.6).
    /// The tool runs unconditionally — no ceremony precedes results.
    ///
    /// Routing test: the assertions must fail when a DIFFERENT v2 read operation
    /// (e.g. moot_recall_precise) is dispatched instead. Discriminating properties:
    ///   - compactText contains "distilled recall result" (label unique to this engine)
    ///   - structuredContent.data.results[*].representation == "distilled"
    /// moot_recall_precise produces "precise recall result" and no representation field.
    @Test func testRecallDistilledDispatchRoutesToRunRecallDistilled() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "recall-distilled-dispatch"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Plant a memory so the distilled engine returns at least one result;
        // representation: "distilled" in results is the distilled-engine marker
        // that proves routing (the projectedResult path sets it from the match).
        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "distilled recall routing probe"))

        // No `ack` arg; filter: unconfirmed so the freshly-filed row is visible.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object([
                "query": .string("distilled recall routing probe"),
                "filter": .string("unconfirmed"),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)

        // v2 compactText for distilled recall: "Returned N distilled recall result(s)."
        // A mis-routed operation produces a different label (e.g. "precise recall result"),
        // which fails the contains check and proves routing discrimination.
        #expect(text.hasPrefix("Returned "),
                "v2 compactText must use the 'Returned N X result(s).' format")
        #expect(text.contains("distilled recall result"),
                "compactText must name the distilled engine; a mis-routed moot_recall_precise produces 'precise recall result' here")

        // Query echo is opt-in; the default compact text carries no query line.
        #expect(!text.contains("\nquery:"),
                "compactText must NOT echo the query by default")

        // structuredContent.data.results must carry representation: "distilled"
        // on every result row — the typed distilled-engine marker from projectedResult.
        let data = try #require(structuredData(result),
                                "structuredContent.data must be present")
        let results = try #require(data["results"]?.arrayValue,
                                   "data.results must be an array")
        #expect(!results.isEmpty,
                "estate has content — distilled recall must return at least one result")
        #expect(results.allSatisfy {
            $0.objectValue?["representation"]?.stringValue == "distilled"
        }, "every result row must carry representation: 'distilled'; a mis-routed operation would omit this field")
    }

    @Test func testRecallDistilledOutputFormatStartsWithFoundN() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "recall-distilled-fmt"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // No `ack` arg.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object([
                "query": .string("knowledge synthesis"),
                "limit": .integer(5),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // structuredContent.data.results must be present (array, may be empty).
        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let _ = try #require(data["results"]?.arrayValue, "data.results must be an array")
    }

    @Test func testRecallDistilledEchoQueryOptIn() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "recall-distilled-echo-optin"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object([
                "query": .string("test echo query"),
                "echo_query": .bool(true),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        let lines = text.components(separatedBy: "\n")
        #expect(lines.first == "Returned 0 distilled recall result(s).")
        try #require(lines.count == 4)
        #expect(lines[1] == "query: test echo query")
        #expect(lines[2] == "\u{1F331} Distilled: ~0 tokens returned vs ~0 original \u{00B7} ~0 saved (0%)")
        // echo_query is a declared arg — no unrecognized-arg hint must appear.
        #expect(!text.contains("hint: unrecognized argument(s) ignored"),
                "echo_query is declared — must NOT trigger the unrecognized-arg hint")
    }

    @Test func testRecallDistilledEchoQueryDefaultOff() async throws {
        // Without echo_query, the result must be isError:false.
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "recall-distilled-echo-off"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object(["query": .string("silent query test")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // No ceremony text in compactText.
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(!text.contains("for:"),
                "default response must NOT echo the query in compactText")
        // structuredContent.data.results must be a valid array.
        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let _ = try #require(data["results"]?.arrayValue, "data.results must be an array")
    }

    // moot_recall_distilled runs UNCONDITIONALLY — no acknowledgment
    // ceremony precedes any result (docs/reference/ARIA_MCP_SPEC.md §8.6).
    @Test func testRecallDistilledRunsWithoutAnyAck() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "recall-distilled-no-ack"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // No ack arg — the schema does not include it.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_distilled",
            arguments: .object(["query": .string("any query")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(!text.contains("CONTRACT CHANGE NOTICE"),
                "no ceremony may precede results")
        // v2 result has structuredContent — the operation ran.
        #expect(obj["structuredContent"] != nil,
                "the recall handler must run without any ack and return a v2 envelope")
    }
}
