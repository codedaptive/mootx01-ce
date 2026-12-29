public protocol MCPToolCaller: Sendable {
    func callTool(name: String, arguments: JSONValue, params: [String: JSONValue]) async throws -> JSONValue
}
