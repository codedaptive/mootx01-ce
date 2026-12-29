import Foundation

public struct RuntimeSession: Sendable, Hashable {
    public let sessionID: UUID; public let packageID: String; public let host: RuntimeHostPolicy
}
