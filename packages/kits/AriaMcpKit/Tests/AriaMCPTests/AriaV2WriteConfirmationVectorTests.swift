import AriaMCPWire
import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 write confirmation vectors")
struct AriaV2WriteConfirmationVectorTests {
    struct Vector: Sendable, CustomTestStringConvertible {
        let tool: String
        let name: String
        let arguments: JSONValue
        let server: JSONValue
        let data: JSONValue
        let text: String
        let noEcho: [String]
        var testDescription: String { name }
    }

    static func vectors() throws -> [Vector] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/aria_v2_write_confirmation_vectors.json")
        let rows = try #require(JSONValue.parse(Data(contentsOf: url)).objectValue?["cases"]?.arrayValue)
        return try rows.map { row in
            let object = try #require(row.objectValue)
            return try Vector(tool: #require(object["tool"]?.stringValue),
                name: #require(object["case"]?.stringValue), arguments: #require(object["arguments"]),
                server: #require(object["server"]), data: #require(object["data"]),
                text: #require(object["text"]?.stringValue),
                noEcho: #require(object["no_echo"]?.arrayValue).compactMap(\.stringValue))
        }
    }

    @Test func coversAllWriteOperations() throws {
        let operations: Set<String> = [
            "moot_confirm_memory", "moot_dream", "moot_erase_memory", "moot_fact_quality_level_set",
            "moot_file_dataset", "moot_file_fact", "moot_file_memory", "moot_hunt_contradictions",
            "moot_jev_judge_set", "moot_json_import", "moot_link_memories", "moot_migration_confirm",
            "moot_migration_run", "moot_monitoring_set", "moot_move_memory", "moot_palace_import",
            "moot_propose_contradictions", "moot_recall_candidate_pick_set", "moot_recall_effort_set",
            "moot_reclassify_fdc", "moot_reindex", "moot_retire_fact", "moot_review_fact",
            "moot_review_tunnel", "moot_update_memory", "moot_vault_export", "moot_vault_import",
            "moot_vault_reconcile", "moot_withdraw_memory", "moot_write_journal",
        ]
        #expect(Set(try Self.vectors().map(\.tool)) == operations)
        #expect(Set(try Self.vectors().map(\.name)).count == (try Self.vectors().count))
    }

    @Test(arguments: try! vectors())
    func replyConforms(_ vector: Vector) throws {
        let result = try confirmation(vector)
        #expect(result.data == vector.data, "\(vector.name): data")
        #expect(result.text == vector.text, "\(vector.name): first text")
        let serialized = try #require(String(data: JSONValue.object([
            "data": result.data, "text": .string(result.text),
        ]).encoded(), encoding: .utf8))
        for key in vector.noEcho {
            var nodes = [vector.arguments]
            for part in key.split(separator: ".") {
                let component = String(part)
                let array = component.hasSuffix("[]")
                let name = array ? String(component.dropLast(2)) : component
                nodes = nodes.flatMap { node -> [JSONValue] in
                    guard let value = node.objectValue?[name] else { return [] }
                    return array ? (value.arrayValue ?? []) : [value]
                }
            }
            let values = nodes.flatMap(strings)
            #expect(!values.isEmpty, "\(vector.name): no_echo must name distinctive string values for \(key)")
            for value in values {
                #expect(!serialized.contains(value), "\(vector.name): echoed argument \(key)")
            }
        }
    }

    private func strings(_ value: JSONValue) -> [String] {
        switch value {
        case .string(let text): [text]
        case .array(let items): items.flatMap(strings)
        case .object(let fields): fields.values.flatMap(strings)
        default: []
        }
    }

    private func confirmation(_ v: Vector) throws -> AriaV2WriteConfirmation {
        switch v.tool {
        case "moot_confirm_memory": AriaV2MemoryMutationConfirmation.confirm(arguments: v.arguments, server: v.server)
        case "moot_dream": AriaV2DreamConfirmation.render(arguments: v.arguments, server: v.server)
        case "moot_erase_memory": AriaV2MemoryMutationConfirmation.erase(arguments: v.arguments, server: v.server)
        case "moot_fact_quality_level_set": AriaV2SettingSetConfirmation.factQualityLevel(arguments: v.arguments, server: v.server)
        case "moot_file_dataset": AriaV2DataMobilityConfirmation.fileDataset(arguments: v.arguments, server: v.server)
        case "moot_file_fact": AriaV2FactFilingConfirmation.file(arguments: v.arguments, server: v.server)
        case "moot_file_memory": AriaV2FileMemoryConfirmation.file(arguments: v.arguments, server: v.server)
        case "moot_hunt_contradictions": AriaV2ContradictionConfirmation.hunt(arguments: v.arguments, server: v.server)
        case "moot_jev_judge_set": AriaV2SettingSetConfirmation.jevJudge(arguments: v.arguments, server: v.server)
        case "moot_json_import": AriaV2DataMobilityConfirmation.jsonImport(arguments: v.arguments, server: v.server)
        case "moot_link_memories": AriaV2MemoryMutationConfirmation.link(arguments: v.arguments, server: v.server)
        case "moot_migration_confirm": AriaV2MigrationConfirmation.confirm(arguments: v.arguments, server: v.server)
        case "moot_migration_run": AriaV2MigrationConfirmation.run(arguments: v.arguments, server: v.server)
        case "moot_monitoring_set": AriaV2SettingSetConfirmation.monitoring(arguments: v.arguments, server: v.server)
        case "moot_move_memory": AriaV2MemoryMutationConfirmation.move(arguments: v.arguments, server: v.server)
        case "moot_palace_import": AriaV2DataMobilityConfirmation.palaceImport(arguments: v.arguments, server: v.server)
        case "moot_propose_contradictions": AriaV2ContradictionConfirmation.propose(arguments: v.arguments, server: v.server)
        case "moot_recall_candidate_pick_set": AriaV2SettingSetConfirmation.candidatePick(arguments: v.arguments, server: v.server)
        case "moot_recall_effort_set": AriaV2SettingSetConfirmation.effort(arguments: v.arguments, server: v.server)
        case "moot_reclassify_fdc": AriaV2DataMobilityConfirmation.reclassify(arguments: v.arguments, server: v.server)
        case "moot_reindex": AriaV2MaintenanceReply.reindex(arguments: v.arguments, server: v.server)
        case "moot_retire_fact": AriaV2FactFilingConfirmation.retire(arguments: v.arguments, server: v.server)
        case "moot_review_fact": AriaV2FactFilingConfirmation.review(arguments: v.arguments, server: v.server)
        case "moot_review_tunnel": AriaV2MemoryMutationConfirmation.review(arguments: v.arguments, server: v.server)
        case "moot_update_memory": AriaV2MemoryMutationConfirmation.update(arguments: v.arguments, server: v.server)
        case "moot_vault_export": AriaV2DataMobilityConfirmation.vaultExport(arguments: v.arguments, server: v.server)
        case "moot_vault_import": AriaV2DataMobilityConfirmation.vaultImport(arguments: v.arguments, server: v.server)
        case "moot_vault_reconcile": AriaV2DataMobilityConfirmation.vaultReconcile(arguments: v.arguments, server: v.server)
        case "moot_withdraw_memory": AriaV2MemoryMutationConfirmation.withdraw(arguments: v.arguments, server: v.server)
        case "moot_write_journal": AriaV2JournalWriteConfirmation.write(arguments: v.arguments, server: v.server)
        default: throw UnknownConfirmationCase(name: v.name)
        }
    }
}

private struct UnknownConfirmationCase: Error { let name: String }
