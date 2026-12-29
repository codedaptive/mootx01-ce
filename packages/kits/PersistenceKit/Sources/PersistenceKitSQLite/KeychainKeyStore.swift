// KeychainKeyStore.swift
//
// The Apple key source for whole-file (Mode 3 / FullDatabase) estate
// encryption — one key per estate. Item operations use a package backend seam
// so tests exercise the same key logic without reading or writing the Keychain.
//
// One 256-bit data key per estate, keyed by the estate's file path (see
// `estateAccount(for:)`), generated once and stored in the Keychain. Every
// process that opens a given estate (the app and the managed server it spawns,
// per the app/engine boundary) derives the same account from the same estate path, loads the
// same key, and passes it to `EstateEncryptionConfig.fullDatabase(key:)`, so
// SQLCipher opens the file with one consistent key. Distinct estates get
// distinct keys: a key compromise
// is scoped to one estate, and deleting an estate disposes its key (`deleteKey`).
//
// Minting: a key is minted only when the Keychain holds no item for the estate
// account. On that mint branch the `inDirectory:` forms first scan the estate's
// own directory with `EstateEncryptionMigrator.encryptedEstate(in:)` and refuse
// to mint over an encrypted estate (R-78): a key minted beside one could never
// open it. The no-directory forms have no directory to scan, so they do not scan.
//
// Key protection:
//   - `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` — the key is available
//     to the resident process for background work after the first device unlock,
//     never leaves the device, and is not synced to iCloud.
//   - A shared `accessGroup` (the app's keychain-access-group entitlement) lets
//     the app and the managed server read the same item. `nil` uses the app's
//     default access group.
//
// The raw symmetric key is stored as a generic-password item. Where stronger
// custody is required, the stored bytes can be a Secure-Enclave-wrapped key the
// caller unwraps — the store contract is unchanged (it returns 32 key bytes).

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

/// Loads, creates, or disposes one estate's whole-file database key in the
/// Keychain. One key per estate, keyed by the estate's file path.
///
/// Tests exercise this logic without Keychain access through the in-memory item
/// backend in `InMemoryDatabaseKeyStore` (PersistenceKitSQLiteTestSupport).
public struct KeychainKeyStore: Sendable {
    /// Service identifier for the keychain item (the bundle-style data-dir id).
    public let service: String
    /// Account/key name within the service. Per-estate accounts are derived from
    /// the estate file path via `estateAccount(for:)`.
    public let account: String
    /// Shared keychain access group, or `nil` for the app's default group.
    public let accessGroup: String?

    let backend: any KeychainItemBackend

    /// The whole-file key length in bytes (AES-256).
    public static let keyByteCount = 32

    /// Creates a store using the system Keychain for this service and account.
    public init(service: String, account: String = "estate-db-key", accessGroup: String? = nil) {
        self.init(service: service, account: account, accessGroup: accessGroup, backend: SecItemBackend())
    }

    /// Supplies item operations for tests while retaining the production key logic.
    package init(service: String, account: String, accessGroup: String?, backend: any KeychainItemBackend) {
        self.service = service
        self.account = account
        self.accessGroup = accessGroup
        self.backend = backend
    }

    /// Per-estate convenience: derive the keychain account from the estate's
    /// file path so each estate gets its own key. The app and the managed server
    /// pass the same estate URL and therefore agree on the account; the
    /// estate-remove path passes the same URL to dispose the key.
    public init(service: String, estateURL: URL, accessGroup: String? = nil) {
        self.init(
            service: service,
            account: Self.estateAccount(for: estateURL),
            accessGroup: accessGroup
        )
    }

    /// Stable per-estate keychain account derived from the estate's file path.
    /// The path is standardized (resolving `.`/`..` and trailing slashes) so two
    /// processes opening the same file derive the same account, then hashed
    /// (SHA-256) to a fixed-length, character-clean account string.
    public static func estateAccount(for url: URL) -> String {
        let path = url.standardizedFileURL.path
        let digest = SHA256.hash(data: Data(path.utf8))
        let hex = digest.map { String(format: "%02x", $0) }.joined()
        return "estate-db-key.\(hex)"
    }
}
#endif
