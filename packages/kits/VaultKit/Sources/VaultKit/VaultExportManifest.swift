import Foundation

/// The vault's export manifest at `.moot/export-manifest.json`: for each exported
/// vault-relative path, the stamp export wrote there. A manifest with no
/// `version` key is legacy (written before stamps named their drawer row).
public struct VaultExportManifest: Sendable, Equatable {
    /// The manifest's path under the vault root.
    public static let relativePath = ".moot/export-manifest.json"
    /// The schema version this codec writes; a merge refuses a newer one.
    public static let schemaVersion = 2

    /// The schema version; `nil` for a legacy manifest.
    public var version: Int?
    /// ISO 8601 instant of the last merge.
    public var exportedAt: String
    /// As read when the manifest has the key, even if it differs from the entry
    /// count; otherwise, and after a merge, the number of entries in `files`.
    public var noteCount: Int
    /// Stamps keyed by vault-relative path (forward slashes, `.md` extension).
    public var files: [String: VaultExportManifestEntry]
    /// Top-level keys this codec does not know, kept so a merge writes them back.
    var unknown: [String: ManifestJSONValue]

    init(
        version: Int?, exportedAt: String, noteCount: Int,
        files: [String: VaultExportManifestEntry], unknown: [String: ManifestJSONValue] = [:]
    ) {
        self.version = version
        self.exportedAt = exportedAt
        self.noteCount = noteCount
        self.files = files
        self.unknown = unknown
    }

    /// This manifest with `stamps` applied, at `schemaVersion`.
    ///
    /// A stamped path's entry is replaced whole: nothing of the old entry (its
    /// `drawerID` or unknown keys) carries over, because each stamp names the row
    /// it certifies. Unstamped entries and top-level unknown keys are kept. A
    /// legacy manifest keeps none of its old entries: its hashes certify no row,
    /// and under version 2 they would read as certifications. `exportedAt` is
    /// `stampedAt` in UTC ISO 8601; `noteCount` is the resulting entry count.
    public func merging(_ stamps: [String: VaultExportManifestEntry], stampedAt: Date) -> VaultExportManifest {
        var result = self
        if version == nil { result.files = [:] }
        result.files.merge(stamps) { _, stamp in stamp }
        result.version = Self.schemaVersion
        result.exportedAt = ISO8601DateFormatter().string(from: stampedAt)
        result.noteCount = result.files.count
        return result
    }
}
