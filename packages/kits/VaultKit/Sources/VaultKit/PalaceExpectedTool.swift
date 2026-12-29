import Foundation

/// One tool the pump depends on, with the argument facts a faithful call
/// requires: the tool must exist, every `requiredArgs` entry must still
/// appear in the live required set, and `suppliedArgs` is the set the pump
/// actually sends (so a newly-required arg outside this set is a breaking drift).
public struct PalaceExpectedTool: Sendable, Equatable {
    /// The MCP tool name (e.g. `mempalace_add_drawer`).
    public let name: String
    /// The arguments the pump treats as required — they must remain present
    /// in the live schema's required set (removal is breaking drift).
    public let requiredArgs: Set<String>
    /// Every argument the pump can supply for this tool. A live required arg
    /// outside this set is breaking drift (the pump cannot satisfy it).
    public let suppliedArgs: Set<String>

    public init(name: String, requiredArgs: Set<String>, suppliedArgs: Set<String>) {
        self.name = name
        self.requiredArgs = requiredArgs
        self.suppliedArgs = suppliedArgs
    }
}
