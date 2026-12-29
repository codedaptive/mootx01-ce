import AriaMCPWire
import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 write confirmation schema conformance")
struct AriaV2WriteConfirmationSchemaConformanceTests {
    struct Vector: Sendable, CustomTestStringConvertible {
        let tool: String
        let name: String
        let arguments: JSONValue
        let server: JSONValue
        let data: JSONValue
        var testDescription: String { name }
    }

    static func vectors() throws -> [Vector] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_v2_write_confirmation_vectors.json")
        let cases = try #require(JSONValue.parse(Data(contentsOf: url)).objectValue?["cases"]?.arrayValue)
        return try cases.map { item in
            let row = try #require(item.objectValue)
            return try Vector(tool: #require(row["tool"]?.stringValue), name: #require(row["case"]?.stringValue),
                              arguments: #require(row["arguments"]), server: #require(row["server"]),
                              data: #require(row["data"]))
        }
    }

    private func dataSchema(for tool: String) throws -> JSONValue {
        let registry = AriaV2SelectedCatalog.registry(environment: ["MOOTX01_VAULT": "1"])
        let operation = try #require(registry.operations.first { $0.publicName == tool }, "Missing operation \(tool)")
        return try #require(operation.projection.outputSchema.objectValue?["properties"]?.objectValue?["data"],
                            "Missing data schema for \(tool)")
    }

    @Test(arguments: try! vectors())
    func expectedAndActualDataConform(_ vector: Vector) throws {
        let schema = try dataSchema(for: vector.tool)
        let expectedIssues = violations(vector.data, schema: schema, path: "data")
        #expect(expectedIssues.isEmpty, "\(vector.name): fixture data: \(expectedIssues)")
        let actual = try confirmation(vector).data
        let actualIssues = violations(actual, schema: schema, path: "data")
        #expect(actualIssues.isEmpty, "\(vector.name): builder data: \(actualIssues)")
    }

    @Test func validatorRejectsUndeclaredKeyInEmptyMoveData() throws {
        let schema = try dataSchema(for: "moot_move_memory")
        #expect(violations(.object([:]), schema: schema, path: "data").isEmpty)
        let errors = violations(.object(["unexpected_key": .string("r370-extra")]), schema: schema, path: "data")
        #expect(errors.contains { $0.contains("unexpected_key") }, "An extra data key must be rejected: \(errors)")
    }

    private func violations(_ value: JSONValue, schema: JSONValue, path: String) -> [String] {
        guard let spec = schema.objectValue else { return ["\(path): schema is not an object"] }
        var errors: [String] = []
        if let variants = spec["oneOf"]?.arrayValue {
            let matching = variants.filter { violations(value, schema: $0, path: path).isEmpty }.count
            if matching != 1 { errors.append("\(path): oneOf matched \(matching) branches") }
        }
        if let variants = spec["anyOf"]?.arrayValue,
           !variants.contains(where: { violations(value, schema: $0, path: path).isEmpty }) {
            errors.append("\(path): no anyOf branch matched")
        }
        if let constant = spec["const"], value != constant { errors.append("\(path): const mismatch") }
        if let allowed = spec["enum"]?.arrayValue, !allowed.contains(value) { errors.append("\(path): not in enum") }
        guard let type = spec["type"]?.stringValue else { return errors }
        switch type {
        case "object":
            guard let object = value.objectValue else { return errors + ["\(path): expected object"] }
            for key in spec["required"]?.arrayValue?.compactMap(\.stringValue) ?? [] where object[key] == nil {
                errors.append("\(path): required key \(key) is missing")
            }
            let properties = spec["properties"]?.objectValue ?? [:]
            for (key, child) in object {
                if let childSchema = properties[key] {
                    errors += violations(child, schema: childSchema, path: "\(path).\(key)")
                } else if spec["additionalProperties"] == .bool(false) {
                    errors.append("\(path): undeclared key \(key)")
                } else if let additional = spec["additionalProperties"], additional.objectValue != nil {
                    errors += violations(child, schema: additional, path: "\(path).\(key)")
                }
            }
        case "array":
            guard let array = value.arrayValue else { return errors + ["\(path): expected array"] }
            if let itemSchema = spec["items"] {
                for (index, child) in array.enumerated() {
                    errors += violations(child, schema: itemSchema, path: "\(path)[\(index)]")
                }
            }
        case "string":
            guard let text = value.stringValue else { return errors + ["\(path): expected string"] }
            if spec["format"] == .string("uuid"), UUID(uuidString: text) == nil { errors.append("\(path): invalid UUID") }
            if let minimum = spec["minLength"]?.integerValue, Int64(text.unicodeScalars.count) < minimum {
                errors.append("\(path): string shorter than minLength")
            }
        case "integer":
            guard let integer = value.integerValue else { return errors + ["\(path): expected integer"] }
            if let minimum = spec["minimum"]?.integerValue, integer < minimum { errors.append("\(path): below minimum") }
        case "number":
            switch value {
            case .integer, .double: break
            default: errors.append("\(path): expected number")
            }
        case "boolean":
            if value.boolValue == nil { errors.append("\(path): expected boolean") }
        case "null":
            if value != .null { errors.append("\(path): expected null") }
        default: errors.append("\(path): unsupported schema type \(type)")
        }
        return errors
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
        default: throw UnknownWriteConfirmationTool(name: v.tool)
        }
    }
}

private struct UnknownWriteConfirmationTool: Error { let name: String }
