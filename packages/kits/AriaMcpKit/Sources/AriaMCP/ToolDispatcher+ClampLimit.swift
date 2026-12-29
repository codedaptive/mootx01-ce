import AriaMCPWire
import Foundation
import ServingLib

// MARK: - Decode helpers

extension ToolDispatcher {
    /// Hard ceiling for all caller-supplied `limit`/`count`/`k` arguments at the
    /// MCP tool boundary. Every tool that accepts a numeric quantity must clamp
    /// through `clampLimit` before passing the value into the substrate.
    static let limitHardCeiling = 500

    static func clampLimit(
        _ raw: Int?,
        argument: String,
        default defaultValue: Int = 20,
        ceiling: Int = limitHardCeiling
    ) throws -> Int {
        guard let raw else { return defaultValue }
        guard raw > 0 else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "\(argument) must be 1 or greater; received \(raw)"
            )
        }
        return min(raw, ceiling)
    }
}
