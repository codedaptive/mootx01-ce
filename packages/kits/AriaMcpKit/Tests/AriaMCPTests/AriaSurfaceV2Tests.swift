// AriaSurfaceV2Tests.swift: the ARIA v2 selected-surface suite, its dispatcher and fixture helpers, and the attributed distilled get.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 selected surface", .serialized)
struct AriaSurfaceV2Tests {
    static let pinnedEnvironment = [
        BenchClock.envKey: "2026-09-08T00:00:00Z",
    ]

    func makeDispatcher(
        frozen: Bool = false,
        control: V2RecordingMonitoringControl? = nil,
        environment: [String: String] = [:]
    ) async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-surface-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (
            ToolDispatcher(
                kit: kit,
                handle: handle,
                monitoringControl: control,
                environment: Self.pinnedEnvironment.merging(environment) { _, override in override },
                posture: frozen ? .frozen : .live),
            kit,
            handle)
    }

    @Test func distilledGetUsesAttributedOracleAcrossV2SingleAndBatch() async throws {
        #expect(RecallDistillation.converter == .intentSpanV23Attributed)
        let vectors = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../../../libs/ContextDistillLib/Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v23-attributed.jsonl")
        let sample = try #require(String(contentsOf: vectors, encoding: .utf8).split(separator: "\n").last)
        let oracle = try #require(JSONValue.parse(Data(sample.utf8)).objectValue)
        let original = try #require(oracle["original"]?.stringValue)
        let expected = try #require(oracle["ai_text"]?.stringValue)
        #expect(oracle["applied_enrichment_trailer"] == .string(""))
        #expect(expected.unicodeScalars.count > 512)
        #expect(expected != original)
        #expect(expected != AriaV2Envelope.compactText(original))
        let (dispatcher, kit, handle) = try await makeDispatcher()
        let filed = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string(original), "subject": .string("Attributed distillation oracle"), "location": .string("converter-parity")]))
        let id = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
        for batch in [false, true] {
            let args: [String: JSONValue] = [batch ? "memory_ids" : "memory_id": batch ? .array([.string(id)]) : .string(id), "depth": .string("distilled")]
            let result = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object(args))
            let row = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue)
            #expect(row["distilled"] == .string(expected))
            #expect(row["content"] == nil)
        }
        try await kit.close(handle)
    }

    private func fixtureURL() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance/aria_v2_mission01_vectors.json")
    }

    func loadFixture() throws -> [String: Any] {
        let data = try Data(contentsOf: fixtureURL())
        guard let root = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw CocoaError(.fileReadCorruptFile)
        }
        return root
    }

    func mission02CatalogOperation(_ name: String) throws -> [String: JSONValue] {
        let conformanceDir = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
        let fixture = try JSONValue.parse(Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_mission02_vectors.json")))
        let operations = try #require(fixture.objectValue?["catalog"]?.objectValue?["operations"]?.arrayValue)
        var operation = try #require(operations.first {
            $0.objectValue?["name"]?.stringValue == name
        }?.objectValue)
        // Patch outputSchema.properties.data from the appropriate side fixture,
        // resolving local $ref values (three families: recall/lens, core, edge).
        if name.hasPrefix("moot_lens_") || name.hasPrefix("moot_recall_") {
            // Recall and lens family: typed data schemas live in the recall_lens side
            // fixture; $ref values within that fixture use the $defs stanza.
            let schemas = try JSONValue.parse(Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_output_schemas_recall_lens.json")))
            let defs = schemas.objectValue?["$defs"] ?? .object([:])
            let dataSchema = try #require(schemas.objectValue?["operations"]?.objectValue?[name]?.objectValue?["data_schema"])
            operation = patchOutputSchemaData(operation, data: resolveLocalSchemaRefs(dataSchema, definitions: defs))
        } else if name == "moot_synthesize" || ["moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import"].contains(name) {
            // Core family: typed data schemas live in the core side fixture;
            // $ref values within that fixture use the definitions stanza.
            let schemas = try JSONValue.parse(Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_output_schemas_core.json")))
            let defs = schemas.objectValue?["definitions"] ?? .object([:])
            let dataSchema = try #require(schemas.objectValue?["operations"]?.objectValue?[name]?.objectValue?["data_schema"])
            operation = patchOutputSchemaData(operation, data: resolveLocalSchemaRefs(dataSchema, definitions: defs))
        } else if ["moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
                   "moot_vault_status", "moot_vault_reconcile"].contains(name) {
            // Edge family: typed data schemas live in the edge side fixture with no
            // $refs to resolve.
            let schemas = try JSONValue.parse(Data(contentsOf: conformanceDir.appendingPathComponent("aria_v2_output_schemas_edge.json")))
            let dataSchema = try #require(schemas.objectValue?["operations"]?.objectValue?[name]?.objectValue?["data_schema"])
            operation = patchOutputSchemaData(operation, data: resolveLocalSchemaRefs(dataSchema, definitions: .null))
        }
        return operation
    }

    /// Recursively resolves JSON Schema $ref values of the form "#/definitions/Name"
    /// or "#/$defs/Name" using the supplied definitions map.
    ///
    /// When a prefixed $ref's name is absent from the definitions map, this
    /// returns .null. An unprefixed $ref is left intact (child recursion),
    /// because external references are not resolved.
    private func resolveLocalSchemaRefs(_ value: JSONValue, definitions: JSONValue) -> JSONValue {
        switch value {
        case .object(let dict):
            // $ref at this level: replace the whole node with the resolved definition.
            if let ref = dict["$ref"]?.stringValue {
                let defName: String?
                if ref.hasPrefix("#/definitions/") {
                    defName = String(ref.dropFirst("#/definitions/".count))
                } else if ref.hasPrefix("#/$defs/") {
                    defName = String(ref.dropFirst("#/$defs/".count))
                } else {
                    defName = nil
                }
                if let defName {
                    // A prefixed ref whose name is absent from the map resolves to
                    // null.
                    guard let resolved = definitions.objectValue?[defName] else {
                        return .null
                    }
                    return resolveLocalSchemaRefs(resolved, definitions: definitions)
                }
            }
            // Recursively resolve every child.
            var out = [String: JSONValue]()
            for (key, child) in dict {
                out[key] = resolveLocalSchemaRefs(child, definitions: definitions)
            }
            return .object(out)
        case .array(let elements):
            return .array(elements.map { resolveLocalSchemaRefs($0, definitions: definitions) })
        default:
            return value
        }
    }

    /// Replaces outputSchema.properties.data in a fixture operation dict.
    private func patchOutputSchemaData(_ operation: [String: JSONValue], data: JSONValue) -> [String: JSONValue] {
        guard var outputSchema = operation["outputSchema"]?.objectValue,
              var properties = outputSchema["properties"]?.objectValue else {
            return operation
        }
        properties["data"] = data
        outputSchema["properties"] = .object(properties)
        var patched = operation
        patched["outputSchema"] = .object(outputSchema)
        return patched
    }

    func fixtureVector(_ name: String, from root: [String: Any]) throws -> [String: Any] {
        guard let vector = (root["vectors"] as? [[String: Any]])?.first(where: { $0["name"] as? String == name }) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        return vector
    }

    private func expectedMCPResult(_ name: String, from root: [String: Any]) throws -> JSONValue {
        let vector = try fixtureVector(name, from: root)
        guard let expected = vector["expected_mcp_result"] else {
            throw CocoaError(.fileReadCorruptFile)
        }
        return try JSONValue.from(expected)
    }

    func testIdentity() -> FirstPartyServerIdentity {
        FirstPartyServerIdentity(
            name: "aria-v2-test",
            binaryVersion: "test",
            instanceIdentifier: UUID(),
            estateIdentifier: UUID(),
            descriptorGeneration: 1,
            credentialGeneration: 1,
            contractRevision: 1,
            mcpProtocolVersion: "2025-03-26")
    }

    func listedToolNames(_ dispatcher: ARIA_MCPDispatcher) async throws -> [String] {
        let response = try #require(await dispatcher.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/list", params: nil)))
        guard case .result(let result) = response.payload else {
            Issue.record("tools/list did not return a result")
            return []
        }
        return result.objectValue?["tools"]?.arrayValue?.compactMap {
            $0.objectValue?["name"]?.stringValue
        } ?? []
    }

    func expectInactiveTeachmeRejected(_ dispatcher: ARIA_MCPDispatcher) async throws {
        let response = try #require(await dispatcher.handle(JSONRPCRequest(
            id: .integer(2), method: "tools/call",
            params: .object([
                "name": .string("moot_inactive_legacy_memory_action"),
                "arguments": .object(["teachme": .bool(true)]),
            ]))))
        guard case .error(let error) = response.payload else {
            Issue.record("inactive v1 tool unexpectedly returned a result")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
    }
}
