import Foundation

public struct RuntimeCapability: Sendable, Equatable {
    public let packageID: String; public let taskKind: String
    public let supported: Bool; public let eligibilityReason: String?
    public let configured: Bool; public let lazyReady: Bool
}
