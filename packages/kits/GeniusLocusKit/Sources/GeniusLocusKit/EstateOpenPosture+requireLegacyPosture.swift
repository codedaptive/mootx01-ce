import Foundation

#if canImport(Security) && canImport(PersistenceKitSQLite)
extension EstateOpenPosture {

    /// Checks that the posture `declared` matches the legacy estate database at `databaseURL`, and returns
    /// `declared`. Callers run it on the legacy database before anything is resolved or relocated, so that no
    /// key is minted at the new path while a legacy key exists. It reads only: it writes and relocates nothing.
    ///
    /// An absent or empty database with a key held for it is refused whatever `declared` is. With no key held
    /// it passes: there is nothing to relocate, and a fresh install is not refused. Over any other file `.off`
    /// passes, and `.encrypted` on a plaintext file passes while the key is held (encryption pending).
    ///
    /// - Throws: `EstateOpenPosture.PostureMismatch` when a key is held for an absent or empty database or the
    ///   file contradicts the declaration, or the error `custody` throws when its key lookup fails.
    public static func requireLegacyPosture(declared: EstateManifest.Encryption, databaseURL: URL,
                                            custody: any GLKEstateKeyCustody) throws -> EstateManifest.Encryption {
        // A legacy estate has no EstateRecord. It is the owner's registered estate before relocation, so its
        // key is looked up as a registered estate's.
        func keyHeld() throws -> Bool {
            try pendingKeyHeld(databaseURL: databaseURL, registered: true, custody: custody)
        }
        let file = fileState(at: databaseURL)
        if file == .absent || file == .empty {
            guard try !keyHeld() else { throw PostureMismatch.keyHeldForAbsentLegacyDatabase }
            return declared
        }
        guard declared != .off else { return declared }
        let pending = try declared == .encrypted && file == .plaintext && keyHeld()
        try requireRequestedPosture(declared: declared, file: file, pending: pending)
        return declared
    }
}
#endif
