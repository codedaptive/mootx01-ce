extension BridgeServer {
    /// The JSON schema object for the bridge_status tool, as it appears in
    /// tools/list.
    static func bridgeStatusToolSchema() -> JSONValue {
        .object([
            "name": .string(statusToolName),
            "description": .string(
                "Report the current primary backend, a latency summary per series, "
                    + "and the total count of secondary write failures."),
            "inputSchema": .object([
                "type": .string("object"),
                "properties": .object([:]),
            ]),
        ])
    }
}
