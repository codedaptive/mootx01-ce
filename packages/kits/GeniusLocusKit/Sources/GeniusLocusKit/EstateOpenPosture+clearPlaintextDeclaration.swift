import Foundation

extension EstateOpenPosture {

    /// Clears a stale plaintext declaration, so that install and upgrade can offer encryption. A manifest
    /// stamped below format 1.19 may declare plaintext without an owner's choice; this deletes that manifest
    /// when the database file is plaintext or absent, and never when the file contradicts the declaration.
    ///
    /// Returns true when the manifest was cleared. Returns false and writes nothing when `record` is not a
    /// registered SQLite estate, when anything is at its no-encrypt marker path (the owner's choice), when its
    /// manifest is absent, unreadable, declares another posture or is stamped 1.19 or later, and when the
    /// database file is empty: an empty file opens as a new estate and keeps its declared posture.
    ///
    /// - Throws: `PostureMismatch.plaintextDeclaredOnNonPlaintextFile` when the file is not a plaintext
    ///   database, leaving the manifest in place, or the `EstateCatalogError` of `catalog`'s removal, which
    ///   refuses when anything is at the database path of a file classed as absent.
    public static func clearPlaintextDeclaration(of record: EstateRecord, in catalog: EstateCatalog) throws -> Bool {
        // The marker is checked by lstat, so a dangling link there still counts as the owner's marker, and a
        // path that cannot be inspected is not taken as absent.
        guard record.backend == .sqlite, record.kind == .registered,
              EstateCatalog.lstatState(of: record.legacyEncryptionOptOutURL) == .absent,
              let manifest = try? EstateCatalog.readManifest(of: record),
              manifest.encryption == .plaintext, manifest.formatVersion < .v1_19 else { return false }
        switch fileState(at: record.databaseURL) {
        case .plaintext:
            try catalog.unlinkManifest(of: record)
            return true
        case .absent:
            // `fileState` classes a directory or a dangling link at the database path as absent;
            // `removeManifest` checks the path by lstat and refuses when anything is there.
            try catalog.removeManifest(of: record)
            return true
        case .ciphertext:
            throw PostureMismatch.plaintextDeclaredOnNonPlaintextFile
        case .empty:
            return false
        }
    }
}
