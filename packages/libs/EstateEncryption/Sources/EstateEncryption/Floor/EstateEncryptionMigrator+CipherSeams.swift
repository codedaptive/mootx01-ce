extension EstateEncryptionMigrator {
    /// The linked engine as the entry-point check reads it. `versionNumber` is
    /// `SQLITE_VERSION_NUMBER`. `cipherVersion` is the text `PRAGMA cipher_version`
    /// returns, or nil when that statement gives no row or a NULL. The live engine is
    /// read by `checkLinkedEngine`; `linkedEngineOverride` supplies a different one.
    struct LinkedEngine: Sendable, Equatable {
        let versionNumber: Int32
        let cipherVersion: String?
    }

    /// Test seam. When set, `checkLinkedEngine` reads this value instead of the linked
    /// library, so the wiring vectors can drive the three entry points against an engine
    /// other than the one linked. It is a `@TaskLocal`: it applies only inside
    /// `$linkedEngineOverride.withValue(_:operation:)` and does not leak into other tasks.
    /// Nothing outside the tests sets it.
    @TaskLocal static var linkedEngineOverride: LinkedEngine? = nil

    /// A test status for the post-keying check, including a keying that leaves no codec
    /// after SQLCipher's failed first initialisation, which must be refused.
    struct CipherStatusOverride: Sendable, Equatable {
        /// The reported status; nil models no row or NULL and refuses a keying with
        /// no active codec, including SQLCipher's failed first initialisation.
        let status: String?
    }

    /// Test seam for refusing a keying that leaves no codec, including SQLCipher's
    /// failed first initialisation. When set, `requireCipherActive` skips the
    /// query and checks `status`. The override is scoped to `withValue` and restored
    /// on every exit; nothing outside the tests sets it.
    @TaskLocal static var cipherStatusOverride: CipherStatusOverride? = nil
}
