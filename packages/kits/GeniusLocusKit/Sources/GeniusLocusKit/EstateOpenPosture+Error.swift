// EstateOpenPosture+Error.swift
//
// Why an estate could not be opened with the posture its file requires.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    /// Why an estate could not be opened with the posture its file requires,
    /// or why no key could be provided. Every case is fail-closed: the caller
    /// aborts, never creates a new estate, never retries as plaintext.
    public enum Error: Swift.Error, CustomStringConvertible {
        /// The manifest declares plaintext or off over ciphertext. Only upgrade can correct it.
        case declarationContradictsEncryptedFile(databaseURL: URL, declared: EstateManifest.Encryption)
        /// An encrypted estate cannot obtain a key. `underlying` identifies the custody failure,
        /// transient record or directory policy that prevents it.
        case encryptedEstateKeyMissing(databaseURL: URL, underlying: String)
        /// The database is absent or empty, its own manifest declares encryption,
        /// and no custody key exists. Refused before the first-key mint; no key or
        /// estate file is created and the manifest is unchanged.
        case encryptedManifestWithoutKey(database: URL, manifest: URL)
        /// The Keychain refused the operation; carries the underlying text.
        case keychainUnavailable(String)
        /// The Keychain returned something that is not a usable key.
        case malformedKey(count: Int)
        /// This platform has no Keychain.
        case unsupportedPlatform
        /// The record's backend keeps the database outside the directory
        /// (PostgreSQL), so there is no file whose header decides a posture
        /// and no per-estate key. The caller opens the backend directly.
        case backendHasNoDatabaseFile(name: String, backend: String)
        /// The `estate.json` of the record, or of the database's own directory,
        /// or the files beside it, failed the catalog's manifest gate (an unknown
        /// key, a foreign name, a linked estate directory, a symbolic link among
        /// the estate files). Carries the catalog's refusal; the refused call does
        /// not proceed on a guessed declaration.
        case manifestRefused(EstateCatalogError)
        /// The database is a zero-length regular file with more than one
        /// link: another name reaches the same file (R-55, EstateEncryption
        /// Caller duty 9). Thrown before any key is loaded or created, for
        /// every record kind; the file and the key are left as they are.
        case estateFileHasOtherLinks(databaseURL: URL)
        /// The canonical estate file is absent, or is a zero-length regular file, and
        /// `<estate>.pre-encryption` is present beside it (R-93, EstateEncryption Caller
        /// duty 12): a failed swap left the plaintext original in that aside and did not
        /// bring it back. Thrown before any key is loaded or created, for every record
        /// kind, harness builds included; nothing is written, and the aside and any key
        /// are left as they are. `recovery` is the aside's path, the text the library's
        /// guard reports.
        case preEncryptionOrphan(databaseURL: URL, recovery: String)
        case newEstateRefused(EstateCatalogError)
        case estateEncryptionOff(databaseURL: URL)
        case plaintextDeclared(databaseURL: URL)
        /// `relocateKey` found a key held for the destination database path that relocation
        /// may not replace: it differs from the old path's key, cannot be read, or belongs
        /// to a database already at the destination. Nothing was written: no key was stored
        /// or removed.
        case keyConflict(destination: URL)

        public var description: String {
            switch self {
            case let .estateFileHasOtherLinks(databaseURL):
                // The Rust `EstateOpenPostureError::EstateFileHasOtherLinks`
                // words this sentence identically.
                return "the estate file at \(databaseURL.path) has other links: it is empty and another name "
                    + "reaches the same file. Refusing to open it as a new estate, because its contents "
                    + "would also reach that other name. Remove the other links or the empty file, then "
                    + "open again."
            case let .preEncryptionOrphan(_, recovery):
                // EstateEncryption owns this wording (R-93). The Rust
                // `EstateOpenPostureError::PreEncryptionOrphan` has the same wording. The
                // recovery path is the guard's own text, so it names the aside the guard checked.
                // Both ports build it by the same rules (EstateEncryption ruling 5). For an
                // absolute path, such as a catalog record path, the text is the same in both
                // ports. A relative path can differ: the Rust guard joins it to the current
                // directory first, and the Swift guard takes the path text as given.
                return EstateEncryptionMigrator.MigrationError.preEncryptionOrphan(recovery: recovery).description
            case let .backendHasNoDatabaseFile(name, backend):
                return "estate '\(name)' is on the \(backend) backend, which has no database file to open with a posture"
            case let .declarationContradictsEncryptedFile(databaseURL, declared):
                return "the estate file at \(databaseURL.path) is encrypted, but its manifest declares \(declared.rawValue). "
                    + "Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest."
            case let .encryptedEstateKeyMissing(databaseURL, underlying):
                // The account is derived from the estate PATH, so the likeliest
                // cause is that the estate moved, not that the item was deleted.
                // There is no escrow: a key that cannot be located makes the
                // estate permanently unreadable, so the message must be actionable.
                #if canImport(Security) && canImport(PersistenceKitSQLite)
                let account = KeychainKeyStore.estateAccount(for: databaseURL)
                #else
                let account = "(no Keychain on this platform)"
                #endif
                return """
                    the estate at \(databaseURL.path) is encrypted but its key could not be \
                    loaded (\(underlying)). Refusing to continue: opening it without the \
                    correct key would fail, and creating a new estate would hide the \
                    existing one.

                    The key is looked up by the estate's PATH — Keychain service \
                    "\(MootProductIdentity.Keychain.estateKeyService)", account "\(account)". \
                    If this estate was MOVED, the key is still in the Keychain under the \
                    OLD path's account and this lookup cannot find it. Move the estate \
                    back to its original path and the key resolves again. There is no \
                    escrow copy: do not delete the Keychain item.
                    """
            case let .encryptedManifestWithoutKey(database, manifest):
                return "the estate at \(database.path) cannot be opened: its manifest \(manifest.path) "
                    + "declares it encrypted, but its database file holds no data and no key was ever made for it. "
                    + "An estate left this way was created manifest-first, before its key. MOOTx01 will not make a key "
                    + "for an estate whose manifest already declares encryption. The estate holds no data: remove it and create it again."
            case let .keychainUnavailable(detail):
                return "estate encryption key unavailable from the Keychain: \(detail)"
            case let .malformedKey(count):
                return "estate encryption key is malformed: expected \(EstateOpenPosture.keyByteCount) bytes, got \(count)"
            case .unsupportedPlatform:
                return "estate encryption key custody is not available on this platform"
            case let .manifestRefused(underlying):
                return "estate manifest refused before the open posture could be decided: \(underlying)"
            case let .newEstateRefused(refusal):
                return refusal.description
            case let .estateEncryptionOff(databaseURL):
                return "the estate at \(databaseURL.path) records encryption off: it has no key, and none is read, made or restored for it"
            case let .plaintextDeclared(databaseURL):
                return "the estate at \(databaseURL.path) declares plaintext in its estate.json: it has no key, and none is made for it"
            case let .keyConflict(destination):
                return "the key held for \(destination.path) cannot be shown to be this estate's: it differs, cannot be read, or belongs to a database already there; the key was not moved and nothing was written"
            }
        }
    }
}
