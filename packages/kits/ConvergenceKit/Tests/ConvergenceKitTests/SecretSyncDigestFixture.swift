import Foundation
@testable import ConvergenceKit

/// A fixed record digest whose every byte is `byte`, shared by the SecretSync contract,
/// protocol and recovery-authority tests.
func digest(_ byte: UInt8) throws -> SecretRecordDigest {
    try SecretRecordDigest(
        bytes: Data(repeating: byte, count: SecretRecordDigest.byteCount)
    )
}
