import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import ServingLib

@Suite("ARIA catalog cutover pins")
struct AriaCatalogCutoverPinTests {
    @Test func vaultOffCapabilityDigestPin() {
        #expect(AriaV2SelectedCatalog.capabilityDigest(environment: ["MOOTX01_VAULT": "0"])
            == "afdeb268f74646f0e7fa3147fe1b0443f1ce4fce338942ea5be110d8479396eb")
    }

    private static let firstPartyAnnotationRows: [(name: String, readOnly: Bool, destructive: Bool, openWorld: Bool)] = [
        ("moot_file_memory", false, true, false),
        ("moot_memory_get", true, false, false),
        ("moot_memory_list", true, false, false),
        ("moot_memory_search", true, false, false),
        ("moot_update_memory", false, true, false),
        ("moot_withdraw_memory", false, true, false),
        ("moot_erase_memory", false, true, false),
        ("moot_confirm_memory", false, true, false),
        ("moot_move_memory", false, true, false),
        ("moot_link_memories", false, true, false),
        ("moot_review_tunnel", false, true, false),
        ("moot_connection_proposals", true, false, false),
        ("moot_file_fact", false, true, false),
        ("moot_fact_search", true, false, false),
        ("moot_retire_fact", false, true, false),
        ("moot_review_fact", false, true, false),
        ("moot_read_journal", true, false, false),
        ("moot_recall_precise", true, false, false),
        ("moot_list_lenses", true, false, false),
        ("moot_lens_keystones", true, false, false),
        ("moot_lens_theme_weather", true, false, false),
        ("moot_lens_cohesion", true, false, false),
        ("moot_lens_contradiction", true, false, false),
        ("moot_lens_drift", true, false, false),
        ("moot_estate_status", true, false, false),
        ("moot_drain_status", true, false, false),
        ("moot_rebuild_status", true, false, false),
        ("moot_timing_report", true, false, false),
    ]

    @Test func firstPartyAnnotationVector() {
        let tools = FirstPartyProviderCatalog.projectedTools
        #expect(Set(tools.map(\.name)) == Set(Self.firstPartyAnnotationRows.map(\.name)))
        #expect(tools.count == 28)
        let byName = Dictionary(uniqueKeysWithValues: tools.map { ($0.name, $0.annotations) })
        for row in Self.firstPartyAnnotationRows {
            let expected: JSONValue = .object([
                "readOnlyHint": .bool(row.readOnly),
                "destructiveHint": .bool(row.destructive),
                "openWorldHint": .bool(row.openWorld),
            ])
            #expect(byName[row.name] == expected, "annotations of \(row.name)")
        }
    }

    @Test func liveToolsListMatchesPluginFixture() throws {
        let fixtureURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../../../../distribution/plugin/tests/fixtures/swift_tools_list.json")
            .standardizedFileURL
        let fixture = try JSONValue.parse(Data(contentsOf: fixtureURL))
        let fixtureTools = try #require(fixture.objectValue?["tools"]?.arrayValue)
        let expected = try Self.keyedByName(fixtureTools)

        let liveTools = try ToolProjection.tools(environment: [:]).map { tool in
            var entry: [String: JSONValue] = [
                "name": .string(tool.name),
                "description": .string(tool.description),
                "inputSchema": tool.inputSchema,
            ]
            entry["outputSchema"] = tool.outputSchema
            entry["annotations"] = tool.annotations
            return try JSONValue.parse(JSONValue.object(entry).encoded())
        }
        let actual = try Self.keyedByName(liveTools)

        #expect(expected.count == 93)
        let missing = Set(expected.keys).subtracting(actual.keys).sorted()
        let extra = Set(actual.keys).subtracting(expected.keys).sorted()
        #expect(missing.isEmpty && extra.isEmpty, "missing \(missing), extra \(extra)")
        let differing = expected.keys.filter { name in
            actual[name].map { $0 != expected[name] } ?? false
        }.sorted()
        #expect(differing.isEmpty, "differing tools: \(differing)")
    }

    private static func keyedByName(_ tools: [JSONValue]) throws -> [String: JSONValue] {
        try Dictionary(uniqueKeysWithValues: tools.map { tool in
            (try #require(tool.objectValue?["name"]?.stringValue), tool)
        })
    }
}
