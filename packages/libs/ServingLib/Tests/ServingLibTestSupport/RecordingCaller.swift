import ServingLib

package actor RecordingCaller: MCPToolCaller {
    package private(set) var calls: [(name: String, arguments: JSONValue, params: [String: JSONValue])] = []

    package init() {}

    package func callTool(name: String, arguments: JSONValue, params: [String: JSONValue]) async throws -> JSONValue {
        calls.append((name, arguments, params))
        return .object(["called": .string(name)])
    }
}
