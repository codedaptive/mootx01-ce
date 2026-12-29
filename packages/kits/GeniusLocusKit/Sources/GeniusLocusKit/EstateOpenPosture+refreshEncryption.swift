import PersistenceKit

extension EstateOpenPosture {

    package static func refreshEncryption(_ requested: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
                                          for record: EstateRecord) throws -> EstateManifest.Encryption? {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try refreshEncryption(requested, declaration: declaration, for: record, custody: KeychainEstateKeyCustody())
        #else
        return try refreshEncryption(requested, declaration: declaration, for: record) {
            pendingKeyHeld(databaseURL: record.databaseURL, registered: true)
        }
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func refreshEncryption(_ requested: EstateEncryptionConfig, declaration: EstateManifest.Encryption?,
                                  for record: EstateRecord, custody: any GLKEstateKeyCustody) throws -> EstateManifest.Encryption? {
        try refreshEncryption(declaredEncryption(for: requested), declaration: declaration, for: record, custody: custody)
    }

    package static func refreshEncryption(_ requested: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
                                          for record: EstateRecord, custody: any GLKEstateKeyCustody) throws -> EstateManifest.Encryption? {
        try refreshEncryption(requested, declaration: declaration, for: record) {
            try pendingKeyHeld(databaseURL: record.databaseURL, registered: true, custody: custody)
        }
    }
    #endif

    private static func refreshEncryption(_ requested: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
                                          for record: EstateRecord, keyHeld: () throws -> Bool) throws -> EstateManifest.Encryption? {
        if record.kind == .transient {
            guard declaration != .encrypted else { throw PostureMismatch.encryptedDeclaredOnTransientEstate }
            return .off
        }
        // A ciphertext file is never recorded plaintext or off: a plaintext or off request, and an encrypted
        // request under a plaintext or off declaration (SPEC: a declaration the file contradicts), are refused
        // before any key call and before the off shortcut below can record off without reading the file.
        let contradicts = requested != .encrypted || declaration == .off || declaration == .plaintext
        if contradicts, case .sqlite = record.backend, fileState(at: record.databaseURL) == .ciphertext {
            throw PostureMismatch.plaintextRequestedOnNonPlaintextFile
        }
        if requested == .off || declaration == .off { return .off }
        guard case .sqlite = record.backend else { return requested }
        let file = fileState(at: record.databaseURL)
        let pending = try file == .plaintext && keyHeld()
        if let declaration {
            try requireRequestedPosture(declared: declaration, file: file, pending: pending)
        }
        return pending ? declaration : requested
    }
}
