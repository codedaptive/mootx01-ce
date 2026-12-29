import Foundation

/// The live shape of one tool as read from `tools/list`: its name and its
/// `inputSchema.required` set. Optional properties are not modeled — only the
/// two facts drift detection asserts.
public struct PalaceLiveTool: Sendable, Equatable {
    /// The live MCP tool name.
    public let name: String
    /// The live `inputSchema.required` argument names.
    public let requiredArgs: Set<String>

    public init(name: String, requiredArgs: Set<String>) {
        self.name = name
        self.requiredArgs = requiredArgs
    }

    /// Parse the live tools from a `tools/list` result's `tools` array (as a
    /// loosely-typed JSON value). Each entry contributes its `name` and its
    /// `inputSchema.required` (empty when absent). Tolerant of extra keys.
    public static func parse(toolsListJSON: Data) throws -> [PalaceLiveTool] {
        guard let root = try JSONSerialization.jsonObject(with: toolsListJSON) as? [String: Any],
              let tools = (root["tools"] ?? (root["result"] as? [String: Any])?["tools"]) as? [[String: Any]]
        else {
            throw PalaceDriftError.unreadableToolsList
        }
        return tools.compactMap { entry in
            guard let name = entry["name"] as? String else { return nil }
            let schema = entry["inputSchema"] as? [String: Any]
            let required = Set((schema?["required"] as? [String])?.map { $0 } ?? [])
            return PalaceLiveTool(name: name, requiredArgs: required)
        }
    }
}
