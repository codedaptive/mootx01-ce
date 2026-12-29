// RecipeToolsTests.swift
//
// Coverage for the CognitionKit behaviour-recipe surface on ARIA_MCP:
// the recipe tools project into tools/list with `.recipe` provenance and
// dispatch by name end-to-end against a real in-memory GeniusLocusKit
// estate (no mocks). Mirrors the MultiEstateRoutingTests harness: recalls
// use unconfirmed so freshly-captured rows are visible.
//
// v2 output shape: every dispatch wraps its result in an AriaV2Envelope.
//   content[0].text  = compactText (brief format: "Returned N X result(s).")
//   structuredContent.data = typed payload (results array, summary, cues, etc.)
// Tests check content[0].text for the compact format and structuredContent.data
// for the actual payload.
//
// This file holds the suite declaration and the tools/list projection test.
// The other tests are split by tool:
//   RecipeToolsTests+ConnectedRecall.swift: moot_recall_connected answers and row gates
//   RecipeToolsTests+ConnectedRecallWalk.swift: moot_recall_connected walk hydration filters
//   RecipeToolsTests+GroundedSynthesis.swift: moot_synthesize context and cue ranking
//   RecipeToolsTests+GroundedSynthesisGuards.swift: moot_synthesize guards
//   RecipeToolsTests+LensesAndRetiredTools.swift: analytics lens tools, retired distill names
//   RecipeToolsTests+MigrationAndDream.swift: migration run and confirm, moot_dream
//   RecipeToolsTests+PreciseRecall.swift: moot_recall_precise and its composition validation
//   RecipeToolsTests+RecallDistilled.swift: moot_recall_distilled
//   RecipeToolsTests+ShapedRecall.swift: moot_recall_shaped presets
//   RecipeToolsTests+Support.swift: the shared harness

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

@Suite("Recipe tools")
struct RecipeToolsTests {

    // MARK: - Projection

    /// In v2 the cognition catalog lists all callable recipe + lens tools in
    /// structuredContent.data.tools. The compactText confirms the count.
    /// Migration tools are Tier 7 and absent from the callable cognition set.
    @Test func testListRecipesDispatchEnumeratesCognitionTools() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "lr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object([:]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        // compactText: "Listed N callable cognition tools."
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("callable cognition tools"),
                "compactText must confirm the count of callable tools; got: \(text)")

        // structuredContent.data.tools — array of {name, description, input_schema}.
        let tools = try #require(structuredData(result)?["tools"]?.arrayValue,
            "structuredContent.data.tools must be present")
        let toolNames = tools.compactMap { $0.objectValue?["name"]?.stringValue }
        #expect(toolNames.contains("moot_synthesize"),
                "moot_synthesize must be in the callable tools list")
        #expect(toolNames.contains("moot_list_lenses"),
                "moot_list_lenses must be in the callable tools list")
        // Migration tools are Tier 7 and absent from the cognition menu.
        #expect(!toolNames.contains("moot_run_migration"),
                "migration tools must not appear in the cognition catalog")
        #expect(!toolNames.contains("moot_confirm_migration"),
                "migration tools must not appear in the cognition catalog")
        // The catalog must be non-trivially populated (multiple tools).
        #expect(toolNames.count > 10,
                "callable tools list must be non-trivially populated; got \(toolNames.count)")
    }
}
