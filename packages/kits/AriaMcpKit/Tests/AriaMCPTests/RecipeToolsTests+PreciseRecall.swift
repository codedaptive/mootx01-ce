// RecipeToolsTests+PreciseRecall.swift: moot_recall_precise dispatch and its fail-closed composition validation.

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

    // MARK: - recall_precise dispatch

    /// In v2, moot_recall_precise returns compactText "Returned N precise recall result(s)."
    /// and the results in structuredContent.data.results.
    @Test func testPreciseRecallDispatchReturnsMootTextShape() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "pr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File three near-duplicate memories that differ only by figure.
        for text in [
            "the indemnity was 11 million marks",
            "the indemnity was 46 million marks",
            "the indemnity was 23 million marks",
        ] {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: text))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("the indemnity was 46 million marks"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        // v2 compactText: "Returned N precise recall result(s)."
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("precise recall result"),
                "compactText must confirm precise recall results; got: \(text)")

        // structuredContent.data.results — the ranked matches.
        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let results = try #require(data["results"]?.arrayValue, "data.results must be present")
        #expect(results.count >= 1, "at least one result expected for a matching query")

        // The precise target (46) is surfaced; exact-match must rank it first.
        let firstSubject = results.first?.objectValue?["subject"]?.stringValue ?? ""
        #expect(firstSubject.contains("46 million marks"),
                "the distinctive-number target must rank first; got: '\(firstSubject)'")
    }

    // MARK: - recall_precise composition validation (fail-closed)

    /// An unknown composition name is a caller error. The boundary rejects it
    /// fail-CLOSED: isError:true tool result naming the offending composition.
    /// Characterization: the runner's argument error survives as invalid_argument,
    /// including the sorted valid composition names (also pinned by the shared fixture).
    @Test
    func testPreciseRecallUnknownCompositionFailsClosed() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "pr-unknown-comp"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory", arguments: fileArgs(content: "any content"))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("anything"),
                "composition": .string("no-such-composition"),
            ]))

        let obj = try #require(result.objectValue)
        // Unknown composition must produce a tool error, not a success result.
        #expect(obj["isError"]?.boolValue == true,
                "unknown composition must return a tool error (fail closed)")
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("unknown composition"),
                "the error message must name the offending composition")
        #expect(text.contains("no-such-composition"),
                "the error message must include the invalid value the caller sent")
    }

    /// A known composition name is accepted without error.
    @Test func testPreciseRecallKnownCompositionIsAccepted() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "pr-known-comp"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "the indemnity was 46 million marks"))

        // "hamming+text" is a known grid composition in every build — must succeed.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("indemnity"),
                "composition": .string("hamming+text"),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false,
                "a known composition must dispatch without error")
    }

    /// Absent `composition` arg keeps the default (`text`) behavior.
    /// Absence ≠ unknown: no composition arg must never produce an error.
    @Test func testPreciseRecallAbsentCompositionUsesDefault() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "pr-absent-comp"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "the indemnity was 46 million marks"))

        // No `composition` key at all — must succeed and return the precise recall shape.
        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object(["query": .string("indemnity")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false,
                "absent composition must use the default and succeed")
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("precise recall result"),
                "absent composition must return the precise recall compactText shape")
    }
}
