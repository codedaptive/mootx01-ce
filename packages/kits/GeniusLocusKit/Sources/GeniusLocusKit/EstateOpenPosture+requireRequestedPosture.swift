import PersistenceKit

extension EstateOpenPosture {

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Checks that the posture `requested` declares matches the estate file `record` names, and returns the
    /// declared posture. An encrypted request on a plaintext file is admitted while `custody` holds the
    /// estate's key, because its encryption is pending.
    ///
    /// - Throws: `EstateOpenPosture.PostureMismatch` when the record or file contradicts the request, or the error
    ///   `custody` throws when its key lookup fails.
    public static func requireRequestedPosture(_ requested: EstateEncryptionConfig, for record: EstateRecord,
                                               custody: any GLKEstateKeyCustody) throws -> EstateManifest.Encryption {
        try requireRequestedPosture(declared: declaredEncryption(for: requested), for: record, custody: custody)
    }

    /// Checks that the posture `declared` matches the estate file `record` names, and returns `declared`.
    /// `.encrypted` on a registered record's plaintext file is admitted while `custody` holds the estate's
    /// key, because its encryption is pending. A transient record refuses `.encrypted` without reading
    /// the file or key. `.off` and registered non-SQLite records need no file check.
    ///
    /// - Throws: `EstateOpenPosture.PostureMismatch` when the record or file contradicts the declaration, or the error
    ///   `custody` throws when its key lookup fails.
    public static func requireRequestedPosture(declared: EstateManifest.Encryption, for record: EstateRecord,
                                               custody: any GLKEstateKeyCustody) throws -> EstateManifest.Encryption {
        try requireDeclaredPosture(declared, for: record) {
            try pendingKeyHeld(databaseURL: record.databaseURL, registered: record.kind == .registered, custody: custody)
        }
    }

    private static func requireDeclaredPosture(_ declared: EstateManifest.Encryption, for record: EstateRecord,
                                               keyHeld: () throws -> Bool) throws -> EstateManifest.Encryption {
        guard declared != .off else { return declared }
        if record.kind == .transient {
            guard declared != .encrypted else { throw PostureMismatch.encryptedDeclaredOnTransientEstate }
            return declared
        }
        guard case .sqlite = record.backend else { return declared }
        let file = fileState(at: record.databaseURL)
        let pending = try declared == .encrypted && file == .plaintext && keyHeld()
        try requireRequestedPosture(declared: declared, file: file, pending: pending)
        return declared
    }
    #endif

    /// The posture table shared by the requested-posture check and the declaration refresh. Plaintext declared
    /// over a file classed as ciphertext (encrypted, or not a database) is refused. Encrypted declared over a
    /// plaintext file is refused unless `pending`: the estate's key is held, so its encryption is pending. An
    /// absent or empty file, a file that matches the declaration, and Off pass.
    ///
    /// - Throws: `EstateOpenPosture.PostureMismatch` for the two refusals.
    static func requireRequestedPosture(declared: EstateManifest.Encryption, file: FileState, pending: Bool) throws {
        switch (declared, file) {
        case (.plaintext, .ciphertext):
            throw PostureMismatch.plaintextRequestedOnNonPlaintextFile
        case (.encrypted, .plaintext):
            guard pending else { throw PostureMismatch.encryptedRequestedOnPlaintextFile }
        case (_, .absent), (_, .empty), (.plaintext, .plaintext), (.encrypted, .ciphertext), (.off, _):
            break
        }
    }
}
