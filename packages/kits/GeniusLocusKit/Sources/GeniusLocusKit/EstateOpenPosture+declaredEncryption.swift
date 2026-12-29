import PersistenceKit

extension EstateOpenPosture {

    /// The encryption an estate manifest declares for a requested configuration,
    /// mapped by `requested.mode`: `.plaintext` gives `.plaintext`, `.off` gives
    /// `.off`, and both `.rowEncryption` and `.fullDatabase` give `.encrypted`,
    /// because the manifest records only whether the file is encrypted, not which
    /// scheme encrypts it.
    ///
    /// - Parameter requested: the encryption configuration asked of the estate.
    /// - Returns: the value the estate manifest declares for that request.
    public static func declaredEncryption(for requested: EstateEncryptionConfig) -> EstateManifest.Encryption {
        switch requested.mode {
        case .plaintext: return .plaintext
        case .off: return .off
        case .rowEncryption, .fullDatabase: return .encrypted
        }
    }
}
