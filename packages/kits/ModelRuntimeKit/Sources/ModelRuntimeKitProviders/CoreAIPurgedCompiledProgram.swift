#if os(macOS) && canImport(CoreAI)
import Foundation

struct CoreAIPurgedCompiledProgram: Error, Equatable, CustomStringConvertible {
    let assets: String
    var removed = 0
    var entriesRemoved = 0
    var clearFailure: String? = nil
    var againRemoved: Int? = nil
    var againClearFailure: String? = nil

    var description: String {
        var summary = "purged compiled program: \(assets); assets cleared: \(removed)"
        if let againRemoved { summary += "; cleared again: \(againRemoved)" }
        if let clearFailure { summary += "; clear failed: \(clearFailure)" }
        if let againClearFailure { summary += "; clear failed again: \(againClearFailure)" }
        return summary
    }
}
#endif
