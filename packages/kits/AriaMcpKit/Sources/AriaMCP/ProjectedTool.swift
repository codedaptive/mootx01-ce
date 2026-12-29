import AriaMCPWire

import Foundation
import ServingLib

/// A single tool advertised in `tools/list`.
public struct ProjectedTool: Sendable, Equatable {
    /// MCP tool name, e.g. `"moot_file_memory"`.
    public let name: String
    /// One-line AI-facing description.
    public let description: String
    /// JSON Schema for the tool's argument object.
    public let inputSchema: JSONValue
    /// Where this tool comes from.
    public let provenance: ToolProvenance
    /// JSON Schema for the tool's `structuredContent` result payload,
    /// advertised in `tools/list` as `outputSchema` (the MCP-sanctioned
    /// structured-result mechanism). `nil` for text-only tools — the key
    /// is then omitted from the wire entry entirely.
    public let outputSchema: JSONValue?
    public let annotations: JSONValue?

    public init(
        name: String,
        description: String,
        inputSchema: JSONValue,
        provenance: ToolProvenance,
        outputSchema: JSONValue? = nil,
        annotations: JSONValue? = nil
    ) {
        self.name = name
        self.description = description
        self.inputSchema = inputSchema
        self.provenance = provenance
        self.outputSchema = outputSchema
        self.annotations = annotations
    }
}
