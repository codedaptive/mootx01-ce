public func mcpToolsCallResult(params: JSONValue?, caller: any MCPToolCaller) async throws -> JSONValue {
    guard let object = params?.objectValue, let name = object["name"]?.stringValue else {
        throw JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "tools/call requires a 'name' parameter"
        )
    }
    return try await caller.callTool(
        name: name,
        arguments: object["arguments"] ?? .object([:]),
        params: object
    )
}
