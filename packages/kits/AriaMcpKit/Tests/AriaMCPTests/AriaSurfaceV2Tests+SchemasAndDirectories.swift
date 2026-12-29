// AriaSurfaceV2Tests+SchemasAndDirectories.swift: frozen Mission 02 schemas, the snapshot catalog gate, and the live cognition directories.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

extension AriaSurfaceV2Tests {
    @Test func selectedDatasetCatalogMatchesFrozenMission02Schemas() throws {
        // Gates 44 operations with inputSchema, outputSchema, description, and
        // effect against the frozen mission02 fixture (after patching each
        // operation's data schema from the appropriate side fixture).
        //
        // The inputSchema-only loop below gates 5 further operations. Both loops
        // stay an independent check against the hand-written typed schemas in
        // the side fixtures (aria_v2_output_schemas_*.json); the snapshot test
        // below gates every operation verbatim without side-fixture patching.
        //
        // description is read from ProjectedTool.description (the value the
        // server ships in tools/list, derived from the operation's help.description).
        // effect is read from AriaV2SelectedCatalog.registry via descriptor lookup;
        // it is not carried on ProjectedTool itself.
        let tools = ToolProjection.tools(environment: [:])
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        for name in [
            "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
            "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
            "moot_vault_export", "moot_vault_import",
            "moot_vault_status", "moot_vault_reconcile", "moot_vault_job",
            "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped",
            "moot_recall_composed", "moot_recall_shaped", "moot_recall_distilled", "moot_recall_vague", "moot_recall_walk",
            "moot_lens_keystones", "moot_lens_constellation", "moot_lens_free_association",
            "moot_lens_bias", "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_theme_weather",
            "moot_lens_latent_themes", "moot_lens_drift", "moot_lens_trust_synthesis",
            "moot_lens_partial_cue", "moot_lens_anticipate", "moot_lens_node_motion",
            "moot_lens_successors", "moot_lens_overlap", "moot_lens_divergence",
            "moot_lens_associations", "moot_lens_concepts", "moot_lens_apriori",
            "moot_lens_moment", "moot_lens_rhythm", "moot_lens_precedence",
            "moot_lens_complexity", "moot_synthesize", "moot_dream",
        ] {
            let expected = try mission02CatalogOperation(name)
            let actual = try #require(tools.first { $0.name == name })
            #expect(actual.inputSchema == expected["inputSchema"], "\(name) input schema")
            #expect(actual.outputSchema == expected["outputSchema"], "\(name) output schema")
            #expect(actual.description == expected["description"]?.stringValue, "\(name) description")
            let descriptor = try #require(registry.operation(named: name), "\(name) missing from registry")
            #expect(descriptor.effect.rawValue == expected["effect"]?.stringValue, "\(name) effect")
        }
    }

    @Test func selectedFiniteAndExclusiveInputsMatchFrozenMission02Schemas() throws {
        // Gates 5 operations on inputSchema, description, and effect.
        // moot_file_dataset is shared with the strict loop above, which already
        // checks its outputSchema.
        let tools = ToolProjection.tools(environment: [:])
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        for name in [
            "moot_memory_get", "moot_memory_search", "moot_link_memories",
            "moot_review_tunnel", "moot_file_dataset",
        ] {
            let expected = try mission02CatalogOperation(name)
            let actual = try #require(tools.first { $0.name == name })
            #expect(actual.inputSchema == expected["inputSchema"], "\(name) input schema")
            #expect(actual.description == expected["description"]?.stringValue, "\(name) description")
            let descriptor = try #require(registry.operation(named: name), "\(name) missing from registry")
            #expect(descriptor.effect.rawValue == expected["effect"]?.stringValue, "\(name) effect")
        }
    }

    @Test func snapshotGatesCatalogAgainstMission02Fixture() throws {
        // Snapshot gate: compares every row in the mission02 fixture against the
        // live Swift catalog on four fields — inputSchema, outputSchema, description,
        // and effect — for every operation.
        //
        // What this test proves:
        //   The fixture is generated from the live Swift catalog by
        //   FixtureRegenerator.swift, so this is a snapshot gate. It catches an
        //   unintended catalog change between fixture regenerations; it does not
        //   independently verify the schema, because both sides derive from the same
        //   source.
        //
        // The outputSchema is compared verbatim from the fixture with no patching
        // from the side fixtures (aria_v2_output_schemas_*.json). The loops in
        // selectedDatasetCatalogMatchesFrozenMission02Schemas and
        // selectedFiniteAndExclusiveInputsMatchFrozenMission02Schemas patch the
        // outputSchema for the names they cover; those two loops remain an
        // independent check against a hand-written typed schema.
        //
        // Count gate: a catalog addition fails the live tool count assertion.
        // Both name directions are checked: every fixture row must have a live
        // tool, and every live tool must have a fixture row. A one-directional
        // check would let a catalog addition pass.
        let conformanceDir = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
        let fixtureData = try Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_mission02_vectors.json"))
        let fixture = try JSONValue.parse(fixtureData)
        let fixtureOps = try #require(
            fixture.objectValue?["catalog"]?.objectValue?["operations"]?.arrayValue,
            "fixture must contain catalog.operations array"
        )
        // Derive the name list from the fixture itself — sorted so a future catalog
        // addition enters the loop with no hand edit.
        let fixtureNames: [String] = fixtureOps
            .compactMap { $0.objectValue?["name"]?.stringValue }
            .sorted()
        let fixtureByName: [String: [String: JSONValue]] = Dictionary(
            uniqueKeysWithValues: fixtureNames.compactMap { name -> (String, [String: JSONValue])? in
                guard let op = fixtureOps.first(where: { $0.objectValue?["name"]?.stringValue == name }),
                      let dict = op.objectValue else { return nil }
                return (name, dict)
            }
        )

        let liveTools = ToolProjection.tools(environment: [:])
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        let liveNames = Set(liveTools.map(\.name))

        // Count gates.
        #expect(fixtureOps.count == 93, "fixture must contain exactly 93 operations; got \(fixtureOps.count)")
        #expect(liveTools.count == 93, "live catalog must contain exactly 93 tools; got \(liveTools.count)")

        // Bidirectional name coverage: every fixture row must have a live tool, and
        // every live tool must have a fixture row.
        for name in fixtureNames {
            #expect(liveNames.contains(name), "fixture row \(name) has no live tool")
        }
        for name in liveNames {
            #expect(fixtureByName[name] != nil, "live tool \(name) has no fixture row")
        }

        // Four-field comparison for every fixture row against live.
        for name in fixtureNames {
            guard let expected = fixtureByName[name] else { continue }
            guard let actual = liveTools.first(where: { $0.name == name }) else {
                Issue.record("\(name): live tool missing")
                continue
            }
            #expect(actual.inputSchema == expected["inputSchema"], "\(name) inputSchema")
            #expect(actual.outputSchema == expected["outputSchema"], "\(name) outputSchema")
            #expect(actual.description == expected["description"]?.stringValue, "\(name) description")
            guard let descriptor = registry.operation(named: name) else {
                Issue.record("\(name): missing from registry")
                continue
            }
            #expect(descriptor.effect.rawValue == expected["effect"]?.stringValue, "\(name) effect")
        }
    }

    @Test func selectedCognitionDirectoriesUseLiveTypedRegistries() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let lenses = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object(["verbose": .bool(true)]))
        let lensData = lenses.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let tools = try #require(lensData?["tools"]?.arrayValue)
        // moot_list_lenses emits alphabetically by operation name. The
        // service sorts explicitly; this list pins that contract.
        #expect(tools.map { $0.objectValue?["name"]?.stringValue } == [
            "moot_dream", "moot_hunt_contradictions",
            "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations",
            "moot_lens_bias", "moot_lens_cohesion", "moot_lens_complexity",
            "moot_lens_concepts", "moot_lens_constellation", "moot_lens_contradiction",
            "moot_lens_divergence", "moot_lens_drift", "moot_lens_free_association",
            "moot_lens_keystones", "moot_lens_latent_themes", "moot_lens_moment",
            "moot_lens_node_motion", "moot_lens_overlap", "moot_lens_partial_cue",
            "moot_lens_precedence", "moot_lens_rhythm", "moot_lens_successors",
            "moot_lens_theme_weather", "moot_lens_trust_synthesis",
            "moot_list_lenses", "moot_list_recipes",
            "moot_recall_composed", "moot_recall_connected", "moot_recall_distilled", "moot_recall_precise",
            "moot_recall_scoped", "moot_recall_shaped", "moot_recall_temporal", "moot_recall_vague", "moot_recall_walk",
            "moot_synthesize",
        ])
        for tool in tools {
            let row = try #require(tool.objectValue)
            #expect(row["description"]?.stringValue != nil)
            #expect(row["input_schema"]?.objectValue != nil)
        }
        #expect(lenses.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))

        // verbose:true to fetch the full row including required_capabilities.
        let recipes = try await dispatcher.dispatch(
            name: "moot_list_recipes", arguments: .object(["verbose": .bool(true)]))
        let recipeData = recipes.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let rows = try #require(recipeData?["recipes"]?.arrayValue)
        #expect(rows.count == RecipeCatalog.all.count)
        let first = try #require(rows.first?.objectValue)
        #expect(first["name"] == .string(RecipeCatalog.all[0].name))
        #expect(first["version"] == .string(RecipeCatalog.all[0].version))
        #expect(first["required_capabilities"]?.arrayValue != nil)

        do {
            _ = try await dispatcher.dispatch(
                name: "moot_list_lenses", arguments: .object(["verbose": .string("true")]))
            Issue.record("typed cognition directory accepted a non-boolean verbose value")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }
}
