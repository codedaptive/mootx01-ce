import AriaMCPWire
import ServingLib

public struct AriaV2OperationDescriptor: Sendable, Equatable {
    public let identity: AriaV2OperationIdentity
    public let publicName: String
    public let effect: AriaV2OperationEffect
    public let availability: AriaV2OperationAvailability
    public let inputSchema: JSONValue
    public let projection: AriaV2OperationProjection
    public let help: AriaV2OperationHelp
    public let provenance: ToolProvenance
    public let lensLaneOrder: Int?
    public let annotations: AriaV2ToolAnnotations
    public var isLensLaneMember: Bool { lensLaneOrder != nil }

    public init(
        identity: AriaV2OperationIdentity,
        publicName: String,
        effect: AriaV2OperationEffect,
        availability: AriaV2OperationAvailability,
        inputSchema: JSONValue,
        projection: AriaV2OperationProjection,
        help: AriaV2OperationHelp,
        provenance: ToolProvenance = .interface,
        lensLaneOrder: Int? = nil,
        annotations: AriaV2ToolAnnotations
    ) {
        precondition(!publicName.isEmpty, "A v2 operation public name must not be empty.")
        self.identity = identity
        self.publicName = publicName
        self.effect = effect
        self.availability = availability
        self.inputSchema = inputSchema
        self.projection = projection
        self.help = help
        self.provenance = provenance
        self.lensLaneOrder = lensLaneOrder
        self.annotations = annotations
    }

    public func projectedTool() -> ProjectedTool {
        ProjectedTool(
            name: publicName,
            description: help.description,
            inputSchema: inputSchema,
            provenance: provenance,
            outputSchema: projection.outputSchema,
            annotations: annotations.wireValue
        )
    }
}
