import Foundation

/// One typed field in the deterministic SecretSync canonical frame.
public struct SecretSyncCanonicalField: Sendable, Equatable {
    public let tag: UInt16
    public let value: Data

    public init(tag: UInt16, value: Data) {
        self.tag = tag
        self.value = value
    }
}
