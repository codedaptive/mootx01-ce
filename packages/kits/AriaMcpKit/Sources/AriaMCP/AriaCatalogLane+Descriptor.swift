import AriaMCPWire
import ServingLib

extension AriaCatalogLane {
    static func descriptor(_ operation: [String: JSONValue], name: Name) -> AriaV2OperationDescriptor {
        let description = required(operation, "description", \.stringValue)
        let example = required(operation, "example") { $0 }
        let requires = required(operation, "requires", \.arrayValue)
            .map { AriaV2Capability(rawValue: required($0, "requires", \.stringValue)) }
        return AriaV2OperationDescriptor(
            identity: .init(rawValue: required(operation, "identity", \.stringValue)),
            publicName: required(operation, "name", \.stringValue),
            effect: required(operation, "effect") { $0.stringValue.flatMap(AriaV2OperationEffect.init(rawValue:)) },
            availability: name.availability(requires: Set(requires)),
            inputSchema: required(operation, "input_schema") { $0 },
            projection: .init(
                outputSchema: required(operation, "output_schema") { $0 },
                compactTextDescription: description
            ),
            help: .init(
                description: description,
                intents: required(operation, "intents") { $0.arrayValue?.compactMap(\.stringValue) },
                example: example == .null ? nil : example
            ),
            provenance: required(operation, "provenance") { $0.stringValue.flatMap(provenance(named:)) },
            lensLaneOrder: operation["lens_lane_order"].map { Int(required($0, "lens_lane_order", \.integerValue)) },
            annotations: .init(
                readOnly: required(operation, "read_only", \.boolValue),
                destructive: required(operation, "destructive", \.boolValue),
                openWorld: required(operation, "open_world", \.boolValue)
            )
        )
    }

    private static func provenance(named name: String) -> ToolProvenance? {
        switch name {
        case "interface": .interface
        case "federation": .federation
        case "recipe": .recipe
        case "vault": .vault
        case "community": .community
        case "product": .product
        default: nil
        }
    }
}
