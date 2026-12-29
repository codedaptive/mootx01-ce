public func mcpInitializeResult(
    params: JSONValue?,
    serverName: String,
    serverVersion: String,
    fields: any MCPInitializeFieldSupplier
) -> JSONValue {
    let negotiated = MCPProtocolVersions.negotiate(
        requested: params?.objectValue?["protocolVersion"]?.stringValue
    )
    let serverInfo: [String: JSONValue] = [
        "name": .string(serverName),
        "version": .string(serverVersion),
    ].merging(fields.serverInfoFields()) { _, supplied in supplied }
    let capabilities = fields.capabilityFields().merging(standardCapabilities) { current, _ in current }
    return .object([
        "protocolVersion": .string(negotiated),
        "capabilities": .object(capabilities),
        "serverInfo": .object(serverInfo),
    ])
}

private let standardCapabilities: [String: JSONValue] = [
    "tools": .object([:]),
    "resources": .object([
        "subscribe": .bool(false),
        "listChanged": .bool(false),
    ]),
    "prompts": .object(["listChanged": .bool(false)]),
    "logging": .object([:]),
]
