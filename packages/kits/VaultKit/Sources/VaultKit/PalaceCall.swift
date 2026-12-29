import Foundation

/// The MemPalace call a ``PalaceItem`` maps to: the tool name and its
/// argument map. Generalizes ``PalaceDrawerArgs`` to any of the four nouns.
/// The envelope is already folded into whichever arg carries the noun's text.
/// `Equatable` so the arg-building vectors assert an exact mapping.
public struct PalaceCall: Sendable, Equatable, Codable {
    /// The MemPalace MCP tool name (e.g. `mempalace_add_drawer`).
    public let tool: String
    /// The native arguments for the call, keyed by the MemPalace arg name.
    public let arguments: [String: PalaceJSONValue]

    public init(tool: String, arguments: [String: PalaceJSONValue]) {
        self.tool = tool
        self.arguments = arguments
    }
}
