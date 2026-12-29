// FixtureRegeneratorTests+RegeneratedFixture.swift: rebuilds aria_v2_mission02_vectors.json in memory from the live Swift catalog.
// regeneratedFixture is one body kept whole past the 150-line limit: splitting its reconcile pass would change logic.

import Foundation
import Testing
import AriaMCPWire
import ServingLib
@testable import AriaMCP

extension FixtureRegeneratorTests {

    func regeneratedFixture(from existingData: Data) throws -> Data {
        // Parse the existing fixture.
        guard case .object(var root) = try JSONValue.parse(existingData) else {
            Issue.record("Fixture root is not a JSON object")
            return existingData
        }
        guard case .object(var catalog) = root["catalog"] else {
            Issue.record("catalog key missing or not an object")
            return existingData
        }
        guard case .array(let existingOps) = catalog["operations"] else {
            Issue.record("operations key missing or not an array")
            return existingData
        }

        // Build lookup: existing fixture row by its current name
        // (the fixture may carry the former names of three operations).
        var fixtureByName: [String: [String: JSONValue]] = [:]
        for op in existingOps {
            if case .object(let obj) = op,
               case .string(let name) = obj["name"] {
                fixtureByName[name] = obj
            }
        }

        // Former fixture name -> current public name.
        let renameMap: [String: String] = [
            "moot_confirm_migration": "moot_migration_confirm",
            "moot_run_migration":     "moot_migration_run",
            "moot_federated_search":  "moot_federated_recall",
        ]
        // Reverse: live name -> dead fixture name (for lookup in fixtureByName).
        let reverseRename: [String: String] = .init(
            uniqueKeysWithValues: renameMap.map { ($1, $0) }
        )

        // Live catalog data (vault enabled by default with empty environment).
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        let tools = ToolProjection.tools(environment: [:])
        let toolsByName = Dictionary(uniqueKeysWithValues: tools.map { ($0.name, $0) })

        // Build the updated operations list.
        // registry.operations is already sorted alphabetically by publicName.
        var updatedOps: [[String: JSONValue]] = []

        for descriptor in registry.operations {
            let liveName = descriptor.publicName

            // Find existing fixture row: try live name first, then reverse-rename.
            let deadName = reverseRename[liveName]
            let existingRow: [String: JSONValue]?
            if let row = fixtureByName[liveName] {
                existingRow = row
            } else if let dead = deadName, let row = fixtureByName[dead] {
                existingRow = row
            } else {
                existingRow = nil
            }

            // Projected tool supplies description, inputSchema, and outputSchema.
            let tool = toolsByName[liveName]
            let description  = tool?.description ?? descriptor.help.description
            let inputSchema  = tool?.inputSchema  ?? descriptor.inputSchema
            let outputSchema = tool?.outputSchema ?? descriptor.projection.outputSchema

            // accepted_keys: property names of the live inputSchema, sorted.
            let acceptedKeys = inputSchemaPropertyNames(inputSchema)

            // availability.all_of: sorted required capability raw-values.
            let allOf: [JSONValue] = descriptor.availability.requiredCapabilities
                .map(\.rawValue)
                .sorted()
                .map { .string($0) }

            // Carry help.example and help.nearest_alternative from the existing row.
            var helpExample: JSONValue
            var helpNearest: JSONValue

            if let existing = existingRow,
               case .object(let helpObj) = existing["help"] {
                helpExample = helpObj["example"] ?? .null
                helpNearest = helpObj["nearest_alternative"] ?? .null

                // For a row under a former name: set the inner "name" string in help.example.
                // The arguments are left unchanged.
                if deadName != nil,
                   case .object(var exObj) = helpExample {
                    exObj["name"] = .string(liveName)
                    helpExample = .object(exObj)
                }
            } else {
                // New row (no existing fixture entry): construct a placeholder example
                // with one "example" string per required key from the live inputSchema.
                let required = inputSchemaRequiredKeys(inputSchema)
                var args: [String: JSONValue] = [:]
                for key in required {
                    args[key] = .string("example")
                }
                helpExample = .object([
                    "name":      .string(liveName),
                    "arguments": .object(args),
                ])
                helpNearest = .null
            }

            let row: [String: JSONValue] = [
                "id":           .string(descriptor.identity.rawValue),
                "name":         .string(liveName),
                "description":  .string(description),
                "help": .object([
                    "intent":              .string(descriptor.help.description),
                    "example":             helpExample,
                    "nearest_alternative": helpNearest,
                ]),
                "effect":        .string(descriptor.effect.rawValue),
                "availability":  .object(["all_of": .array(allOf)]),
                "accepted_keys": .array(acceptedKeys.map { .string($0) }),
                "inputSchema":   inputSchema,
                "outputSchema":  outputSchema,
            ]
            updatedOps.append(row)
        }

        // Update the expected_tool_count in the header to reflect the new total.
        if case .object(var roster) = catalog["base_full_feature_roster"] {
            roster["expected_tool_count"] = .integer(Int64(updatedOps.count))
            catalog["base_full_feature_roster"] = .object(roster)
        }

        catalog["operations"] = .array(updatedOps.map { .object($0) })

        // Derive every variant's exact ordered roster from the live projection.
        // The fixture owns variant identity and feature labels; only the live
        // fields (tools and count) are refreshed here.
        let variantEnvironments: [String: [String: String]] = [
            "vault_on_memory_off": ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "0"],
            "vault_off_memory_off": ["MOOTX01_VAULT": "0", "MOOTX01_MEMORY_TOOL": "0"],
            "vault_on_memory_on": ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "1"],
            "vault_off_memory_on": ["MOOTX01_VAULT": "0", "MOOTX01_MEMORY_TOOL": "1"],
        ]
        if case .array(let variants) = catalog["catalog_variants"] {
            let updatedVariants: [JSONValue] = variants.map { variant in
                guard case .object(var variantObj) = variant,
                      case .string(let id) = variantObj["id"],
                      let environment = variantEnvironments[id] else {
                    Issue.record("catalog variant is missing a recognized id")
                    return variant
                }
                let liveNames = ToolProjection.tools(environment: environment).map(\.name)
                variantObj["expected_tool_count"] = .integer(Int64(liveNames.count))
                variantObj["tools"] = .array(liveNames.map { .string($0) })
                return .object(variantObj)
            }
            catalog["catalog_variants"] = .array(updatedVariants)
        } else {
            Issue.record("catalog_variants key missing or not an array")
        }

        // Optional operations are the live memory-on minus memory-off projection
        // under an otherwise identical gate set. Refresh all fields represented by
        // ProjectedTool while retaining fixture-only identity, effect, availability,
        // and help metadata from the existing optional row.
        let memoryOffEnvironment = ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "0"]
        let memoryOnEnvironment = ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "1"]
        let memoryOffNames = Set(
            ToolProjection.tools(environment: memoryOffEnvironment).map(\.name)
        )
        let liveOptionalTools = ToolProjection.tools(environment: memoryOnEnvironment)
            .filter { !memoryOffNames.contains($0.name) }
        if case .array(let existingOptional) = catalog["optional_operations"] {
            let fixtureOptionalByName: [String: [String: JSONValue]] = Dictionary(
                uniqueKeysWithValues: existingOptional.compactMap { value in
                    guard case .object(let row) = value,
                          case .string(let name) = row["name"] else { return nil }
                    return (name, row)
                }
            )
            let updatedOptional: [JSONValue] = liveOptionalTools.compactMap { tool in
                guard var row = fixtureOptionalByName[tool.name] else {
                    Issue.record("live optional tool \(tool.name) has no fixture metadata row")
                    return nil
                }
                row["name"] = .string(tool.name)
                row["description"] = .string(tool.description)
                row["accepted_keys"] = .array(
                    inputSchemaPropertyNames(tool.inputSchema).map { .string($0) }
                )
                row["inputSchema"] = tool.inputSchema
                row["outputSchema"] = tool.outputSchema ?? .null
                return .object(row)
            }
            catalog["optional_operations"] = .array(updatedOptional)
        } else {
            Issue.record("optional_operations key missing or not an array")
        }

        // The production help service owns the non-callable directory roster.
        // Its default roster is currently empty, so the fixture must be empty too.
        let helpRecords = AriaV2HelpService(registry: registry).directoryRecords.map { record in
            JSONValue.object([
                "availability": .array(record.availability.requiredCapabilities
                    .map(\.rawValue).sorted().map { .string($0) }),
                "callable": .bool(record.isCallable),
                "callable_tools": .array(record.callableTools.map { .string($0) }),
                "description": .string(record.description),
                "recipe_id": .string(record.recipeID),
            ])
        }
        catalog["non_callable_help_records"] = .array(helpRecords)

        // Remove moot_memory_recall_transcript from negative_catalog_assertions:
        // the fixture and the live catalog both carry the operation, so the
        // negative assertion is false.
        if case .object(var negAssert) = root["negative_catalog_assertions"] {
            if case .array(let absentArr) = negAssert["absent"] {
                negAssert["absent"] = .array(absentArr.filter {
                    if case .string(let s) = $0, s == "moot_memory_recall_transcript" {
                        return false
                    }
                    return true
                })
            }
            if case .object(var absentReason) = negAssert["absent_reason"] {
                absentReason.removeValue(forKey: "moot_memory_recall_transcript")
                negAssert["absent_reason"] = .object(absentReason)
            }
            root["negative_catalog_assertions"] = .object(negAssert)
        }

        root["catalog"] = .object(catalog)

        // Serialize with all object keys sorted for a deterministic byte sequence.
        let serialized = sortedJSON(.object(root), indent: 0) + "\n"

        return Data(serialized.utf8)
    }
}
