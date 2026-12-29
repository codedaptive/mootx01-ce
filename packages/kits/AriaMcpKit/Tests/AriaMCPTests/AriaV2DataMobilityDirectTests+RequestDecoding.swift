// AriaV2DataMobilityDirectTests+RequestDecoding.swift: data-mobility request decoding: scoped maintenance grammar, the advertised operations, query bounds, dataset sources and surface identity.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import ServingLib
import Testing
import VaultKit
@testable import AriaMCP

extension AriaV2DataMobilityDirectTests {
    @Test("maintenance controls preserve omitted and explicit arguments")
    func scopedMaintenanceGrammar() throws {
        let wing = UUID().uuidString
        let defaults = try AriaV2DataMobilityRequest.decode(tool: "moot_reindex", arguments: .object([:]))
        guard case .reindex(_, let scope, let wingID, let lanes) = defaults else { Issue.record("Expected reindex"); return }
        #expect(scope == nil && wingID == nil && lanes == nil)
        let invalidArguments: [JSONValue] = [.object(["scope": .string("wing")]), .object(["wing_id": .string(wing)]),
            .object(["scope": .string("room")]), .object(["lanes": .string("unknown")])]
        for invalid in invalidArguments {
            #expect(throws: (any Error).self) { try AriaV2DataMobilityRequest.decode(tool: "moot_reindex", arguments: invalid) }
        }
        let scoped = try AriaV2DataMobilityRequest.decode(tool: "moot_reindex",
            arguments: .object(["scope": .string("wing"), "wing_id": .string(wing), "lanes": .string("dense")]))
        guard case .reindex(_, let selectedScope, let selected, let selectedLanes) = scoped else { Issue.record("Expected reindex"); return }
        #expect(selectedScope == "wing" && selected == UUID(uuidString: wing) && selectedLanes == "dense")
        let imported = try AriaV2DataMobilityRequest.decode(tool: "moot_json_import", arguments: .object(["path": .string("seed.json")]))
        guard case .jsonImport(_, _, let returnMap, let topics) = imported else { Issue.record("Expected JSON import"); return }
        #expect(!returnMap && topics == nil)
        let importedWithTopics = try AriaV2DataMobilityRequest.decode(tool: "moot_json_import",
            arguments: .object(["path": .string("seed.json"), "topics": .string("now")]))
        guard case .jsonImport(_, _, _, let selectedTopics) = importedWithTopics else { Issue.record("Expected JSON import"); return }
        #expect(selectedTopics == "now")
        let palaceDefault = try AriaV2DataMobilityRequest.decode(tool: "moot_palace_import",
            arguments: .object(["palace_path": .string("palace")]))
        guard case .palaceImport(_, _, _, let omittedTopics) = palaceDefault else { Issue.record("Expected palace import"); return }
        #expect(omittedTopics == nil)
        let palace = try AriaV2DataMobilityRequest.decode(tool: "moot_palace_import",
            arguments: .object(["palace_path": .string("palace"), "topics": .string("now")]))
        guard case .palaceImport(_, let mode, _, let immediate) = palace else { Issue.record("Expected palace import"); return }
        #expect(mode == .foreground && immediate == "now")
        #expect(throws: (any Error).self) { try AriaV2DataMobilityRequest.decode(tool: "moot_json_import",
            arguments: .object(["path": .string("seed.json"), "topics": .string("later")])) }
    }

    @Test("advertises only source-backed direct mobility lower operations")
    func supportedOperationsAreExplicit() {
        #expect(AriaV2DataMobilityLower.supported == [
            "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
            "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
            "moot_vault_status", "moot_vault_reconcile",
        ])
    }

    @Test("remaining typed lowers retain strict query bounds and projections")
    func remainingLowerRequestsAreStrict() throws {
        let reclassify = try AriaV2DataMobilityRequest.decode(
            tool: "moot_reclassify_fdc", arguments: .object([:]))
        #expect(reclassify.tool == "moot_reclassify_fdc")
        #expect(reclassify.effect == .write)

        let query = try AriaV2DataMobilityRequest.decode(
            tool: "moot_dataset_query",
            arguments: .object([
                "dataset_id": .string("11111111-1111-4111-8111-111111111111"),
                "where": .object(["col": .string("score"), "op": .string("gte"), "val": .integer(1)]),
                "order_by": .array([.object(["col": .string("score"), "dir": .string("desc")])]),
                "limit": .integer(1_000),
                "columns": .array([.string("score")]),
            ]))
        #expect(query.tool == "moot_dataset_query")
        #expect(query.effect == .read)

        do {
            _ = try AriaV2DataMobilityRequest.decode(
                tool: "moot_dataset_query",
                arguments: .object([
                    "dataset_id": .string("11111111-1111-4111-8111-111111111111"),
                    "limit": .integer(1_001),
                ]))
            Issue.record("Expected query limit above 1000 to be refused")
        } catch {}

        do {
            _ = try AriaV2DataMobilityRequest.decode(
                tool: "moot_dataset_query",
                arguments: .object([
                    "dataset_id": .string("11111111-1111-4111-8111-111111111111"),
                    "columns": .array([.string("")]),
                ]))
            Issue.record("Expected an empty projection column to be refused")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    @Test("file dataset requires exactly one inline or CSV source")
    func fileDatasetRejectsMissingOrConflictingSources() throws {
        let base: [String: JSONValue] = ["name": .string("events"), "location": .string("lab")]
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2DataMobilityRequest.decode(
                tool: "moot_file_dataset", arguments: .object(base))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2DataMobilityRequest.decode(
                tool: "moot_file_dataset", arguments: .object(base.merging([
                    "rows": .array([]), "csv_path": .string("/tmp/events.csv"),
                ]) { _, replacement in replacement }))
        }
    }

    @Test("selected mobility tools decode to stable identity and effect")
    func selectedMobilitySurfaceIdentity() throws {
        let cases: [(String, [String: JSONValue], AriaOperation, AriaV2OperationEffect)] = [
            ("moot_reindex", [:], .reindex, .write),
            ("moot_palace_import", ["palace_path": .string("/tmp/palace")], .palaceImport, .write),
            ("moot_json_import", ["path": .string("/tmp/seed.json")], .jsonImport, .write),
            ("moot_vault_status", ["vaultPath": .string("/tmp/vault")], .vaultStatus, .read),
            ("moot_vault_reconcile", ["vaultPath": .string("/tmp/vault")], .vaultReconcile, .write),
        ]

        for (tool, arguments, operation, effect) in cases {
            let request = try AriaSurfaceDecoder.decode(name: tool, arguments: arguments)
            #expect(request.operation.rawValue == operation.rawValue)
            // For these five the published effect and the frozen policy agree:
            // a write is in the mutation inventory, a read is not.
            #expect(ToolMutationInventory.frozenRefusedTools.contains(tool) == (effect == .write),
                    "\(tool) frozen policy disagrees with its effect")
            guard case .dataMobility(let mobility) = request else {
                Issue.record("Expected data-mobility request for \(tool)")
                continue
            }
            #expect(mobility.tool == tool)
            #expect(mobility.effect == effect)
        }
    }
}
