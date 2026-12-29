// RecipeToolsTests+LensesAndRetiredTools.swift: the analytics lens tools (association rules, formal concepts, list_lenses) and the retired distill tool names.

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

extension RecipeToolsTests {

    // MARK: - association_rules dispatch

    /// `moot_lens_associations` takes no `filter` arg; the tool runs over the full
    /// estate without filtering.
    @Test func testAssociationRulesDispatchReturnsOutput() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ar-dispatch"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File some memories so there's co-occurrence to mine.
        for _ in 0..<3 {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string("study content"),
                    "subject": .string("study content"),
                    "location": .string("study"),
                ]))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_lens_associations",
            arguments: .object([:]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("Found"))
        #expect(text.contains("association rules"))
    }

    @Test func testAnalyticsLensToolsAppearInListLenses() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ar-list"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object([:]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        // structuredContent.data.tools — the callable tool list.
        let tools = try #require(structuredData(result)?["tools"]?.arrayValue,
            "structuredContent.data.tools must be present")
        let toolNames = tools.compactMap { $0.objectValue?["name"]?.stringValue }
        // Analytics lens tools are listed by ProjectedTool name.
        #expect(toolNames.contains("moot_lens_associations"),
                "moot_lens_associations must appear in the callable tools list")
        #expect(toolNames.contains("moot_lens_concepts"),
                "moot_lens_concepts must appear in the callable tools list")
    }

    // MARK: - formal_concepts dispatch

    /// `moot_lens_concepts` schema is `schema([], ["recall_limit": .positiveInteger,
    /// "limit": .positiveInteger])`; `filter`, `minSupport`, `maxIntentSize` and
    /// `maxConcepts` are not in the schema.
    @Test func testFormalConceptsDispatchReturnsOutput() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "fc-dispatch"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        for _ in 0..<2 {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string("study content"),
                    "subject": .string("study content"),
                    "location": .string("study"),
                ]))
        }

        // Only limit and recall_limit are in the schema.
        let result = try await dispatcher.dispatch(
            name: "moot_lens_concepts",
            arguments: .object([:]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("Found"))
        #expect(text.contains("concepts"))
    }

    // MARK: - moot_distill / moot_redistill are absent

    @Test func testDistillIsRetiredAndThrowsMethodNotFound() async throws {
        // moot_distill is not a dispatch target — distillation renders inline
        // at read time. Calls must fail with methodNotFound.
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "distill-retired"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_distill",
                arguments: .object([:]))
        }
    }

    @Test func testRedistillIsRetiredAndThrowsMethodNotFound() async throws {
        // moot_redistill is not a dispatch target — distillation renders inline
        // at read time. Calls must fail with methodNotFound.
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "redistill-retired"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_redistill",
                arguments: .object([:]))
        }
    }

    @Test func testConsolidateNameIsUnknownTool() async throws {
        // moot_consolidate is not a dispatch target: the name is reserved for the
        // multi-item consolidation feature, so calls fail with methodNotFound like any
        // unregistered name.
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "consolidate-unknown"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_consolidate",
                arguments: .object(["ack": .string("moot_distill/p1")]))
        }
    }
}
