import Foundation
import CryptoKit

extension JsonImportBridge {
    /// Lowercase-hex SHA-256 of the seed file's exact input bytes.
    /// CryptoKit is a system framework, so there is no package dependency.
    /// Every port must produce the identical digest string.
    static func sha256Hex(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }
}
