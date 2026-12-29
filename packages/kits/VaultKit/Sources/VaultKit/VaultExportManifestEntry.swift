import CryptoKit
import Foundation

/// One file's stamp in the vault export manifest: the SHA-256 of the exact text
/// export wrote at that path and, when the note was rendered from a drawer row,
/// that row's `id` (JSON key `drawerID`).
public struct VaultExportManifestEntry: Sendable, Equatable {
    /// Lowercase hex SHA-256 of the file's UTF-8 bytes as exported.
    public var sha256: String
    /// The `id` of the drawer row the file was rendered from; `nil` when none.
    public var drawerID: String?
    /// Keys this codec does not know, kept so a merge writes them back unchanged.
    var unknown: [String: ManifestJSONValue]

    public init(sha256: String, drawerID: String?) {
        self.init(sha256: sha256, drawerID: drawerID, unknown: [:])
    }

    init(sha256: String, drawerID: String?, unknown: [String: ManifestJSONValue]) {
        self.sha256 = sha256
        self.drawerID = drawerID
        self.unknown = unknown
    }

    /// Lowercase hex SHA-256 of `text`'s UTF-8 bytes.
    public static func sha256Hex(of text: String) -> String {
        SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
    }
}
