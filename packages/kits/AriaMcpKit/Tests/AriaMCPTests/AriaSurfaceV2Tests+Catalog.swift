// AriaSurfaceV2Tests+Catalog.swift: the selected catalog, its fixture variants, vault availability, and tools/list agreeing with dispatch.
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
    @Test func selectedCatalogAdvertisesOnlyReadyTypedHandlers() throws {
        let tools = ToolProjection.tools(environment: [:])
        #expect(tools.map(\.name) == [
            "moot_confirm_memory", "moot_connection_map", "moot_connection_proposals", "moot_connection_search", "moot_dataset_query", "moot_dataset_stats", "moot_drain_status", "moot_dream",
            "moot_erase_memory", "moot_estate_map", "moot_estate_ping", "moot_estate_status",
            "moot_fact_quality_level_set", "moot_fact_quality_level_status",
            "moot_fact_search", "moot_fact_timeline", "moot_federated_recall", "moot_file_dataset", "moot_file_fact", "moot_file_memory",
            "moot_help", "moot_hunt_contradictions",
            "moot_jev_judge_set", "moot_jev_judge_status", "moot_json_import",
            "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations", "moot_lens_bias",
            "moot_lens_cohesion", "moot_lens_complexity", "moot_lens_concepts", "moot_lens_constellation", "moot_lens_contradiction", "moot_lens_divergence",
            "moot_lens_drift", "moot_lens_free_association", "moot_lens_keystones", "moot_lens_latent_themes",
            "moot_lens_moment", "moot_lens_node_motion", "moot_lens_overlap", "moot_lens_partial_cue",
            "moot_lens_precedence", "moot_lens_rhythm", "moot_lens_successors", "moot_lens_theme_weather",
            "moot_lens_trust_synthesis", "moot_link_memories",
            "moot_list_lenses", "moot_list_recipes", "moot_memory_get",
            "moot_memory_list", "moot_memory_recall_transcript", "moot_memory_search", "moot_migration_confirm", "moot_migration_run",
            "moot_monitoring_set", "moot_monitoring_status", "moot_move_memory",
            "moot_palace_import", "moot_propose_contradictions",
            "moot_read_journal", "moot_rebuild_status", "moot_recall_candidate_pick_set", "moot_recall_candidate_pick_status", "moot_recall_composed", "moot_recall_connected",
            "moot_recall_distilled", "moot_recall_effort_set", "moot_recall_effort_status", "moot_recall_precise", "moot_recall_scoped", "moot_recall_shaped", "moot_recall_similar",
            "moot_recall_temporal", "moot_recall_vague", "moot_recall_walk", "moot_reclassify_fdc", "moot_reindex",
            "moot_retire_fact", "moot_review_fact", "moot_review_tunnel", "moot_synthesize", "moot_timing_report", "moot_update_memory",
            "moot_vault_export", "moot_vault_import", "moot_vault_job", "moot_vault_reconcile", "moot_vault_status",
            "moot_withdraw_memory", "moot_write_journal",
        ])
        #expect(tools.count == 93)
        #expect(tools.allSatisfy { $0.outputSchema != nil })
        #expect(tools.allSatisfy { $0.annotations != nil })
        #expect(tools.first { $0.name == "moot_memory_get" }?.annotations == .object([
            "readOnlyHint": .bool(true), "destructiveHint": .bool(false), "openWorldHint": .bool(false),
        ]))
        #expect(tools.first { $0.name == "moot_file_memory" }?.annotations == .object([
            "readOnlyHint": .bool(false), "destructiveHint": .bool(false), "openWorldHint": .bool(false),
        ]))
        #expect(tools.first { $0.name == "moot_erase_memory" }?.annotations == .object([
            "readOnlyHint": .bool(false), "destructiveHint": .bool(true), "openWorldHint": .bool(false),
        ]))
        #expect(tools.first { $0.name == "moot_vault_export" }?.annotations == .object([
            "readOnlyHint": .bool(false), "destructiveHint": .bool(true), "openWorldHint": .bool(true),
        ]))
        let memoryList = try #require(tools.first { $0.name == "moot_memory_list" })
        let dataSchema = memoryList.outputSchema?.objectValue?["properties"]?
            .objectValue?["data"]?.objectValue
        #expect(dataSchema?["additionalProperties"] == .bool(false))
        #expect(dataSchema?["required"]?.arrayValue == [
            .string("memories"), .string("has_more"), .string("revision"),
        ])
        let memorySearch = try #require(tools.first { $0.name == "moot_memory_search" })
        let searchItemProperties = memorySearch.outputSchema?.objectValue?["properties"]?
            .objectValue?["data"]?.objectValue?["properties"]?
            .objectValue?["results"]?.objectValue?["items"]?
            .objectValue?["properties"]?.objectValue
        #expect(searchItemProperties?["excerpt"]?.objectValue == [
            "type": .string("string"), "maxLength": .integer(512),
        ])

        let diagnosticNames = Set([
            "moot_estate_ping", "moot_estate_status", "moot_estate_map",
            "moot_drain_status", "moot_rebuild_status", "moot_timing_report",
        ])
        let diagnosticTools = tools.filter { diagnosticNames.contains($0.name) }
        #expect(Set(diagnosticTools.map(\.name)) == diagnosticNames)
        for tool in diagnosticTools {
            let properties = tool.inputSchema.objectValue?["properties"]?.objectValue
            #expect((properties.map { Set($0.keys) } ?? Set<String>()) == Set(["estate_id"]))
            #expect(tool.inputSchema.objectValue?["additionalProperties"] == .bool(false))
            let data = tool.outputSchema?.objectValue?["properties"]?.objectValue?["data"]?.objectValue
            #expect(data?["additionalProperties"] == .bool(false))
        }

        let mutationNames = Set([
            "moot_update_memory", "moot_withdraw_memory", "moot_erase_memory",
            "moot_confirm_memory", "moot_move_memory", "moot_link_memories", "moot_review_tunnel",
        ])
        let mutationTools = tools.filter { mutationNames.contains($0.name) }
        #expect(Set(mutationTools.map(\.name)) == mutationNames)
        for tool in mutationTools {
            #expect(tool.inputSchema.objectValue?["additionalProperties"] == .bool(false))
            let data = tool.outputSchema?.objectValue?["properties"]?.objectValue?["data"]?.objectValue
            #expect(data != nil)
            #expect(
                data?["oneOf"] != nil
                    || (data?["type"] == .string("object")
                        && data?["additionalProperties"] == .bool(false)))
        }
        let eraseInput = try #require(tools.first { $0.name == "moot_erase_memory" }?.inputSchema.objectValue)
        let eraseProperties = try #require(eraseInput["properties"]?.objectValue)
        #expect(eraseProperties["confirmation"]?.objectValue?["type"] == .string("boolean"))
        #expect(eraseProperties["confirmation"]?.objectValue?["const"] == .bool(true))
        #expect(eraseProperties["reason"]?.objectValue?["type"] == .string("string"))
        #expect(eraseInput["required"]?.arrayValue == [.string("memory_id"), .string("confirmation")])

        let mobilityNames = Set([
            "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
            "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
            "moot_vault_status", "moot_vault_reconcile",
        ])
        let mobilityTools = tools.filter { mobilityNames.contains($0.name) }
        #expect(Set(mobilityTools.map(\.name)) == mobilityNames)
        for tool in mobilityTools where ![
            "moot_reclassify_fdc", "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
        ].contains(tool.name) {
            let data = tool.outputSchema?.objectValue?["properties"]?.objectValue?["data"]?.objectValue
            #expect(data?["additionalProperties"] == .bool(false))
        }
    }

    /// V-f: the migration confirm entry in the selected catalog matches the confirm
    /// contract. A winner is optional, so the input declares no required argument.
    /// The reply names its outcome in `status`, which is `promoted` or `discarded`.
    /// The reply carries outcomes rather than echoing the supplied branch lists.
    @Test func migrationConfirmCatalogEntryDeclaresOptionalWinnerAndStatusEnum() throws {
        let tools = ToolProjection.tools(environment: [:])
        let migrationConfirm = try #require(tools.first { $0.name == "moot_migration_confirm" })
        let inputRequired = migrationConfirm.inputSchema.objectValue?["required"]?.arrayValue ?? []
        #expect(inputRequired.isEmpty, "no input argument is required; got: \(inputRequired)")
        let outputData = try #require(
            migrationConfirm.outputSchema?.objectValue?["properties"]?.objectValue?["data"]?.objectValue)
        let dataProperties = try #require(outputData["properties"]?.objectValue)
        #expect(dataProperties["status"]?.objectValue == [
            "type": .string("string"), "enum": .array([.string("promoted"), .string("discarded")]),
        ])
        let dataRequired = (outputData["required"]?.arrayValue ?? []).compactMap { $0.stringValue }.sorted()
        #expect(dataRequired == ["discard_outcomes", "status"], "got: \(dataRequired)")
        #expect(dataProperties["promoted_branch_id"] == nil)
        #expect(dataProperties["discarded_branch_ids"] == nil)
    }

    @Test func fixtureCatalogVariantsMatchLiveProjectedCatalogs() throws {
        let conformanceDir = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
        let fixture = try JSONValue.parse(Data(contentsOf:
            conformanceDir.appendingPathComponent("aria_v2_mission02_vectors.json")))
        let variants = try #require(
            fixture.objectValue?["catalog"]?.objectValue?["catalog_variants"]?.arrayValue
        )
        let gates: [(id: String, environment: [String: String])] = [
            ("vault_on_memory_off", ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "0"]),
            ("vault_off_memory_off", ["MOOTX01_VAULT": "0", "MOOTX01_MEMORY_TOOL": "0"]),
            ("vault_on_memory_on", ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "1"]),
            ("vault_off_memory_on", ["MOOTX01_VAULT": "0", "MOOTX01_MEMORY_TOOL": "1"]),
        ]

        for gate in gates {
            let variant = try #require(variants.first {
                $0.objectValue?["id"]?.stringValue == gate.id
            }?.objectValue)
            let expectedNames = try #require(variant["tools"]?.arrayValue).compactMap(\.stringValue)
            let expectedCount = try #require(variant["expected_tool_count"]?.integerValue)
            let liveNames = ToolProjection.tools(environment: gate.environment).map(\.name)
            #expect(
                liveNames == expectedNames && liveNames.count == Int(expectedCount),
                "\(gate.id) must match its exact ordered live projection and count"
            )
        }
    }

    /// The ordered tool names of a `catalog_variants` entry in the shared
    /// mission02 fixture (Conformance/aria_v2_mission02_vectors.json).
    private static func fixtureVariantNames(_ id: String) throws -> [String] {
        let conformanceDir = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
        let fixture = try JSONValue.parse(Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_mission02_vectors.json")))
        let variants = try #require(fixture.objectValue?["catalog"]?.objectValue?["catalog_variants"]?.arrayValue)
        let variant = try #require(variants.first { $0.objectValue?["id"]?.stringValue == id }?.objectValue)
        let tools = try #require(variant["tools"]?.arrayValue)
        return tools.compactMap(\.stringValue)
    }

    @Test func selectedCatalogUsesEffectiveVaultAvailabilityForListHelpDispatchAndDigest() async throws {
        let enabled = ToolProjection.tools(environment: [:])
        let explicitlyEnabled = ToolProjection.tools(environment: ["MOOTX01_VAULT": "1"])
        let disabled = ToolProjection.tools(environment: ["MOOTX01_VAULT": "0"])
        #expect(enabled.count == 93)
        #expect(explicitlyEnabled.map(\.name) == enabled.map(\.name))
        // 93 operations less the seven vault-gated ones: the vault operations
        // leave the catalog together when MOOTX01_VAULT is off.
        #expect(disabled.count == 86)
        #expect(disabled.allSatisfy { !$0.name.hasPrefix("moot_vault_") })
        #expect(disabled.allSatisfy { !["moot_palace_import", "moot_json_import"].contains($0.name) })
        // The exact ordered names, pinned to the committed fixture's memory-off
        // variants, so a catalog change the fixture was not regenerated for
        // fails here.
        let vaultOnNames = try Self.fixtureVariantNames("vault_on_memory_off")
        let vaultOffNames = try Self.fixtureVariantNames("vault_off_memory_off")
        #expect(vaultOnNames.count == 93 && vaultOffNames.count == 86)
        #expect(enabled.map(\.name) == vaultOnNames)
        #expect(disabled.map(\.name) == vaultOffNames)
        #expect(
            AriaV2SelectedCatalog.capabilityDigest(environment: ["MOOTX01_VAULT": "0"])
                != AriaV2SelectedCatalog.capabilityDigest
        )

        let (dispatcher, kit, handle) = try await makeDispatcher(
            environment: ["MOOTX01_VAULT": "0"])
        defer { Task { try? await kit.close(handle) } }

        let help = try await dispatcher.dispatch(name: "moot_help", arguments: .object([:]))
        let structured = try #require(help.objectValue?["structuredContent"]?.objectValue)
        let operations = try #require(structured["data"]?.objectValue?["operations"]?.arrayValue)
        #expect(operations.count == 86)
        #expect(operations.allSatisfy {
            $0.objectValue?["name"]?.stringValue != "moot_vault_export"
        })
        #expect(operations.compactMap { $0.objectValue?["name"]?.stringValue }.sorted() == vaultOffNames.sorted())
        #expect(structured["meta"]?.objectValue?["capability_digest"] == .string(
            AriaV2SelectedCatalog.capabilityDigest(environment: ["MOOTX01_VAULT": "0"])))

        do {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_export",
                arguments: .object(["vaultPath": .string("/tmp/disabled")]))
            Issue.record("vault-disabled selected surface dispatched a removed operation")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.methodNotFound)
        }
    }

    @Test func toolsListUsesTheSameSelectedCatalogAsDispatch() async throws {
        let expectedNames = ToolProjection.tools(environment: Self.pinnedEnvironment).map(\.name)
        let (tooling, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let server = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"), tooling: tooling)
        let rawResponse = await server.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/list", params: nil))
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("tools/list did not return a result")
            return
        }
        let tools = try #require(result.objectValue?["tools"]?.arrayValue)
        #expect(tools.compactMap { $0.objectValue?["name"]?.stringValue } == expectedNames)
        #expect(tools.allSatisfy { $0.objectValue?["annotations"] != nil })
        #expect(tools.first { $0.objectValue?["name"] == .string("moot_memory_get") }?
            .objectValue?["annotations"]?.objectValue?["readOnlyHint"] == .bool(true))

        let rawMonitoringResponse = await server.handle(JSONRPCRequest(
            id: .integer(2), method: "tools/call",
            params: .object([
                "name": .string("moot_monitoring_status"),
                "arguments": .object([:]),
            ])))
        let monitoringResponse = try #require(rawMonitoringResponse)
        guard case .result(let monitoringResult) = monitoringResponse.payload else {
            Issue.record("full v2 server did not return typed monitoring inspection")
            return
        }
        #expect(monitoringResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["monitoring"] == .string("unavailable"))
        #expect(monitoringResult.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))
    }
}
