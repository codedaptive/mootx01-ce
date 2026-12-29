// The error a complete-form reference expansion reports when it exceeds its limits.

import Foundation

public struct ReferenceExpansionError: Codable, Equatable, Sendable {
    public let code: String
    public let message: String
    public let attemptedBytes: Int
    public let maxBytes: Int
    public let maxRatio: Int
}
