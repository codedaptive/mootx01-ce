// AriaV2CallChainTests+Support.swift: the marker-appending transform double the call chain tests share.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import ServingLib

/// Append `marker` to a result that is a `.string`. Returns the modified value.
/// Used by transform doubles to prove they ran and to track order.
func appendMarker(_ marker: String) -> @Sendable (String, JSONValue, JSONValue?) async throws -> JSONValue {
    { _, result, _ in
        guard case .string(let s) = result else { return result }
        return .string(s + marker)
    }
}
