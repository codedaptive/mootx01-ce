import Foundation
import GeniusLocusKit

/// Reads and updates the schema, format and encryption recorded in an estate's manifest.
public enum EstateManifestRefresh {

    @discardableResult
    static func refresh(estate: EstateRecord, format: EstateFormatVersion,
                        encryption: EstateManifest.Encryption, now: Date) throws -> Bool {
        let existing = try existingManifest(of: estate)
        let created = existing?.created ?? ISO8601DateFormatter().string(from: now)
        let current = EstateManifest(
            name: estate.name,
            schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: format,
            encryption: encryption,
            created: created)
        if let existing, existing == current { return false }
        try EstateCatalog.writeManifest(current, to: estate)
        return true
    }

    /// Whether the estate's manifest declares plaintext; false when there is no
    /// manifest or it is zero-length. A manifest the catalog refuses throws its `EstateCatalogError`.
    public static func declaresPlaintext(_ estate: EstateRecord) throws -> Bool {
        try declaredEncryption(estate) == .plaintext
    }

    static func existingManifest(of estate: EstateRecord) throws -> EstateManifest? {
        guard FileManager.default.fileExists(atPath: estate.manifestURL.path),
              !EstateCatalog.manifestIsEmpty(estate) else { return nil }
        return try EstateCatalog.readManifest(of: estate)
    }
}
