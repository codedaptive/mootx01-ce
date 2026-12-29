extension BridgeServer {
    /// The JSON schema object for the bridge_set_primary tool, as it appears in
    /// tools/list. Mirrors the MCP tool-descriptor shape
    /// (`{ name, description, inputSchema }`).
    static func bridgeSetPrimaryToolSchema() -> JSONValue {
        .object([
            "name": .string(setPrimaryToolName),
            "description": .string(
                "Switch which memory backend is PRIMARY (serves reads and returns its response to you). " +
                "Writes always fan out to BOTH backends regardless. Effective immediately, mid-session."),
            "inputSchema": .object([
                "type": .string("object"),
                "properties": .object([
                    "backend": .object([
                        "type": .string("string"),
                        "description": .string("The name of the backend to make primary."),
                    ]),
                ]),
                "required": .array([.string("backend")]),
            ]),
        ])
    }
}
