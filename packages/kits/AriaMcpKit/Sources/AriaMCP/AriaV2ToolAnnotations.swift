import AriaMCPWire
import ServingLib

public struct AriaV2ToolAnnotations: Sendable, Equatable {
    public let readOnly: Bool
    public let destructive: Bool
    public let openWorld: Bool

    public init(readOnly: Bool, destructive: Bool, openWorld: Bool) {
        self.readOnly = readOnly
        self.destructive = destructive
        self.openWorld = openWorld
    }

    public var wireValue: JSONValue {
        .object([
            "readOnlyHint": .bool(readOnly),
            "destructiveHint": .bool(destructive),
            "openWorldHint": .bool(openWorld),
        ])
    }
}
