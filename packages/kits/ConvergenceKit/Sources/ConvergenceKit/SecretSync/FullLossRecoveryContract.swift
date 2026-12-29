import Foundation

/// Frozen identifiers and bounds for the full-loss recovery proof suite.
public enum FullLossRecoveryContract {
    public static let suiteIdentifier =
        "mootx01.secret-recovery.full-loss-authorization.v1"
    public static let warningSemanticIdentifier =
        "mootx01.secret-recovery.full-loss-no-erasure-warning.v1"
    public static let warningVersion: UInt16 = 1
    public static let maximumTTLMilliseconds: UInt64 = 300_000
    public static let minimumNonceByteCount = 16
}
