import Foundation

/// Fixed-width opaque digest produced by an injected future implementation.
///
/// This type validates framing only. It performs no hashing.
public struct SecretRecordDigest: Sendable, Hashable {
    public static let byteCount = 32
    public let bytes: Data

    public init(bytes: Data) throws {
        guard bytes.count == Self.byteCount else {
            throw SecretSyncContractError.invalidDigestLength(actual: bytes.count)
        }
        self.bytes = bytes
    }
}
