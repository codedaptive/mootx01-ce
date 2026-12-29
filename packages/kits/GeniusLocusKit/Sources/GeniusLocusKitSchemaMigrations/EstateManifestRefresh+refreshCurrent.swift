import Foundation
import GeniusLocusKit
import PersistenceKitSchemaMigrations

extension EstateManifestRefresh {
    /// Records the current schema and format, keeping the creation date or using `now` for a new
    /// manifest. An upgrade supplies `admission`; an install passes nil. A transient estate records
    /// `.off` for an absent, off or plaintext declaration and refuses an encrypted declaration.
    ///
    /// - Returns: `.written` for a write, `.alreadyMatched` for an unchanged manifest, or `.pending`
    ///   when encryption is pending without a declaration to keep. Only `.written` changes the file.
    /// - Throws: Admission errors, `EstateOpenPosture.PostureMismatch` or key lookup errors before
    ///   reading or writing the manifest, or a catalog error if the manifest cannot be read or written.
    @discardableResult
    public static func refreshCurrent(
        estate: EstateRecord,
        encryption: EstateManifest.Encryption,
        declaration: EstateManifest.Encryption?,
        admission: SchemaUpgradeAdmission?,
        now: Date
    ) throws -> ManifestRefreshOutcome {
        if let admission { _ = try requireSchemaUpgradeAdmission(admission) }
        return try refreshPosture(estate: estate, format: .current, encryption: encryption,
                                  declaration: declaration, now: now)
    }
}
