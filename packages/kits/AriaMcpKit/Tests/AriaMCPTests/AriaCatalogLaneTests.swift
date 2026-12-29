import AriaMCPWire
import ServingLib
import Testing
@testable import AriaMCP

@Suite("Catalog lane parsing")
struct AriaCatalogLaneTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let json: String
        let name: AriaCatalogLane.Name
        let header: [String: JSONValue]
        let descriptor: AriaV2OperationDescriptor
    }

    private static let inputSchema: JSONValue = .object(["type": .string("object"), "required": .array([.string("q")])])
    private static let outputSchema: JSONValue = .object(["type": .string("object")])

    private static func expected(
        identity: String, name: String, effect: AriaV2OperationEffect,
        availability: AriaV2OperationAvailability, example: JSONValue?, lensLaneOrder: Int?,
        annotations: AriaV2ToolAnnotations
    ) -> AriaV2OperationDescriptor {
        AriaV2OperationDescriptor(
            identity: .init(rawValue: identity), publicName: name, effect: effect, availability: availability,
            inputSchema: inputSchema,
            projection: .init(outputSchema: outputSchema, compactTextDescription: "Does a thing."),
            help: .init(description: "Does a thing.", intents: ["find", "list"], example: example),
            provenance: .interface, lensLaneOrder: lensLaneOrder, annotations: annotations
        )
    }

    private static func operation(_ fields: String) -> String {
        """
        {"description": "Does a thing.", "intents": ["find", "list"], "provenance": "interface",
         "input_schema": {"type": "object", "required": ["q"]}, "output_schema": {"type": "object"}, \(fields)}
        """
    }

    static let rows: [Row] = [
        Row(
            testDescription: "mcp, requires vault, no lens order",
            json: #"{"operations": [\#(operation(#""identity": "vault_export", "name": "moot_vault_export", "effect": "write", "example": null, "requires": ["vault"], "read_only": false, "destructive": true, "open_world": true"#))]}"#,
            name: .mcp, header: [:],
            descriptor: expected(
                identity: "vault_export", name: "moot_vault_export", effect: .write,
                availability: .init(requiredCapabilities: [.init(rawValue: "vault")]),
                example: nil, lensLaneOrder: nil,
                annotations: .init(readOnly: false, destructive: true, openWorld: true))
        ),
        Row(
            testDescription: "mcp, base set, lens order and example",
            json: #"{"operations": [\#(operation(#""identity": "lens_drift", "name": "moot_lens_drift", "effect": "read", "example": {"wing": "w"}, "requires": [], "read_only": true, "destructive": false, "open_world": false, "lens_lane_order": 20"#))]}"#,
            name: .mcp, header: [:],
            descriptor: expected(
                identity: "lens_drift", name: "moot_lens_drift", effect: .read,
                availability: .init(requiredCapabilities: [.init(rawValue: "core")]),
                example: .object(["wing": .string("w")]), lensLaneOrder: 20,
                annotations: .init(readOnly: true, destructive: false, openWorld: false))
        ),
        Row(
            testDescription: "first party, lane availability and header",
            json: #"{"contract_version": "9.1.0", "capabilities": ["memory.read"], "operations": [\#(operation(#""identity": "first_party_memory_read", "name": "moot_memory_get", "effect": "read", "example": null, "requires": [], "read_only": true, "destructive": false, "open_world": false"#))]}"#,
            name: .firstParty,
            header: ["contract_version": .string("9.1.0"), "capabilities": .array([.string("memory.read")])],
            descriptor: expected(
                identity: "first_party_memory_read", name: "moot_memory_get", effect: .read,
                availability: .init(lanes: [.firstParty]), example: nil, lensLaneOrder: nil,
                annotations: .init(readOnly: true, destructive: false, openWorld: false))
        ),
    ]

    @Test(arguments: rows)
    func parsesLaneIntoDescriptors(_ row: Row) {
        let lane = AriaCatalogLane(json: row.json, name: row.name)
        #expect(lane.header == row.header)
        #expect(lane.descriptors == [row.descriptor])
    }
}
