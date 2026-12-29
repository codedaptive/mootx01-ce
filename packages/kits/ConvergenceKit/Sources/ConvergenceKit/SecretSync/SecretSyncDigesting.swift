import Foundation

/// Digest implementations receive canonical bytes through this seam.
/// ConvergenceKit deliberately does not select or implement a hash here.
public protocol SecretSyncDigesting: Sendable {
    func digest(canonicalBytes: Data) throws -> SecretRecordDigest
}
