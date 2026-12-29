import Foundation

// SourceRef, a pointer to an external source artifact by path and content hash.
// MARK: - SourceRef

/// A pointer to an external source artifact — a file reference, never
/// the bytes.
///
/// Per Vault import/export (b), VaultKit references attachments by path +
/// content hash rather than copying blobs into the substrate. `SourceRef` is a
/// kit-level value type that rides frontmatter; it is not a substrate primitive.
public struct SourceRef: Codable, Sendable, Equatable {

    /// Filesystem (or vault-relative) path of the referenced artifact.
    public var path: String

    /// Content hash of the artifact, so a re-import can detect drift
    /// without re-reading the bytes. Format is adapter-defined. The Obsidian
    /// adapter does not populate it (attachments are out of scope for the core),
    /// but the field is on the boundary so a producer that carries attachments
    /// needs no reshape.
    public var contentHash: String

    /// MIME type of the artifact, when known.
    public var mime: String?

    /// Size of the artifact in bytes, when known.
    public var byteSize: Int?

    public init(path: String, contentHash: String, mime: String? = nil, byteSize: Int? = nil) {
        self.path = path
        self.contentHash = contentHash
        self.mime = mime
        self.byteSize = byteSize
    }
}
