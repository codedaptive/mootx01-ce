import Foundation

/// A single drift finding — what changed, named precisely so the operator can
/// see exactly which tool/arg moved.
public enum PalaceDriftFinding: Sendable, Equatable, CustomStringConvertible {
    /// An expected tool is absent from the live surface (renamed/removed).
    case toolMissing(name: String)
    /// An arg the pump treats as required is no longer in the live required
    /// set — the pump's assumptions about the tool no longer hold.
    case requiredArgRemoved(tool: String, arg: String)
    /// The live schema requires an arg the pump does not supply — the pump
    /// would write an incomplete call.
    case newRequiredArgUnsupplied(tool: String, arg: String)

    public var description: String {
        switch self {
        case .toolMissing(let name):
            return "tool '\(name)' is missing from the live MemPalace surface (renamed or removed)"
        case .requiredArgRemoved(let tool, let arg):
            return "tool '\(tool)' no longer requires '\(arg)' that the pump depends on"
        case .newRequiredArgUnsupplied(let tool, let arg):
            return "tool '\(tool)' now requires '\(arg)', which the pump does not supply"
        }
    }
}
