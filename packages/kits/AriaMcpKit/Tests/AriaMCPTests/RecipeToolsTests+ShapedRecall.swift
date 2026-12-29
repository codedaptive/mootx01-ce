// RecipeToolsTests+ShapedRecall.swift: moot_recall_shaped dispatch over the named RecallShape presets.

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

    // MARK: - recall_shaped (named RecallShape preset surface)

    /// A known preset dispatches and returns v2 precise recall shape.
    @Test func testShapedRecallDispatchReturnsMootTextShape() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "sr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        for text in [
            "the river flows north past the old mill",
            "the mountain trail climbs steeply at dawn",
        ] {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: text))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_recall_shaped",
            arguments: .object([
                "query": .string("river mill"),
                "preset": .string("structural"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // v2 compactText confirms the recall completed.
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("recall result"),
                "compactText must confirm recall completed; got: \(text)")
        // Results must be present in structuredContent.data.
        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let _ = try #require(data["results"]?.arrayValue, "data.results must be an array")
    }

    /// An unknown preset name is a caller error — the boundary rejects it
    /// fail-CLOSED with a tool error naming the offending preset.
    /// Characterization: the runner's argument error survives as invalid_argument,
    /// including the sorted valid preset names (also pinned by the shared fixture).
    @Test
    func testShapedRecallUnknownPresetFailsClosed() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "sr-unknown"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory", arguments: fileArgs(content: "any content"))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_shaped",
            arguments: .object([
                "query": .string("anything"),
                "preset": .string("no-such-preset"),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true,
                "unknown preset must return a tool error (fail closed)")
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("unknown preset"))
        #expect(text.contains("no-such-preset"))
    }

    /// An absent `preset` arg uses the unsteered balanced default and succeeds.
    /// Absence ≠ unknown: no preset arg must never produce an error.
    @Test func testShapedRecallAbsentPresetUsesBalanced() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "sr-absent"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "the harbour lights flicker in the fog"))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_shaped",
            arguments: .object(["query": .string("harbour")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false,
                "absent preset must use balanced and succeed")
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("recall result"),
                "absent preset must return the recall compactText shape")
    }

    /// Every roster name is accepted by the MCP boundary and returns a valid
    /// result. Mirrors testShapedRecallDispatchReturnsMootTextShape but
    /// exercises each preset through the full dispatch chain.
    @Test func testShapedRecallEveryRosterPresetAccepted() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "sr-float-metric"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "the tide rises past the sea wall at dusk"))

        for presetName in RecallShape.presetNames {
            let result = try await dispatcher.dispatch(
                name: "moot_recall_shaped",
                arguments: .object([
                    "query": .string("tide sea wall"),
                    "preset": .string(presetName),
                    "filter": .string("unconfirmed"),
                    "limit": .integer(10),
                ]))

            let obj = try #require(result.objectValue)
            #expect(obj["isError"]?.boolValue == false,
                    "\(presetName) must be accepted (is a valid preset name)")
            let text = try #require(
                obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
            #expect(text.contains("recall result"),
                    "\(presetName) must return a recall result compactText")
        }
    }
}
