public func mcpToolsListResult(source: any MCPToolListSource) async -> JSONValue {
    let entries: [JSONValue] = await source.toolDescriptors().map { tool in
        var entry: [String: JSONValue] = [
            "name": .string(tool.name),
            "description": .string(tool.description),
            "inputSchema": tool.inputSchema,
        ]
        if let outputSchema = tool.outputSchema {
            entry["outputSchema"] = outputSchema
        }
        if let annotations = tool.annotations {
            entry["annotations"] = annotations
        }
        return .object(entry)
    }
    return .object(["tools": .array(entries)])
}
