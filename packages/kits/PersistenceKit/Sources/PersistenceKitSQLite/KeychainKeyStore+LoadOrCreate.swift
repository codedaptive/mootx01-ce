// KeychainKeyStore+LoadOrCreate.swift
//
// Load-or-create, delete, store and read-existing for an estate key.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

extension KeychainKeyStore {
    /// Return the existing key, or generate, store (owner-only, after-first-unlock,
    /// this-device-only), and return a fresh 256-bit key. Idempotent: concurrent
    /// first-callers race on `SecItemAdd`; the loser re-reads the winner's item.
    ///
    /// Does not scan for an encrypted estate: this form has no directory.
    /// Use `loadOrCreateKey(inDirectory:)` when an estate directory is available.
    public func loadOrCreateKey() throws -> Data {
        try loadOrMintKey(beforeMint: {})
    }

    /// Return the existing key, or mint one, refusing to mint over an encrypted
    /// estate (R-78). `directory` is the estate's own directory: the one holding
    /// the estate file.
    ///
    /// An existing Keychain item is returned as `loadOrCreateKey()` returns it,
    /// and the directory is not consulted. Only on the mint branch is the
    /// directory scanned, before any random bytes are drawn, with the published
    /// `EstateEncryptionMigrator.encryptedEstate(in:)`. An encrypted estate there,
    /// or a scan that cannot list the directory, throws `backendUnavailable` and
    /// makes no key, as `createFirstKey(inDirectory:)` does. A failed process
    /// initialisation in the manifest check throws
    /// `StorageError.sqliteInitializeFailed(rc:)` instead (R-272), also making
    /// no key. A directory that does not exist holds no estate, and the key is minted.
    ///
    /// Tests exercise this logic without Keychain access through the in-memory item
    /// backend in `InMemoryDatabaseKeyStore` (PersistenceKitSQLiteTestSupport).
    public func loadOrCreateKey(inDirectory directory: URL) throws -> Data {
        try loadOrMintKey(beforeMint: { try refuseEncryptedEstate(in: directory) })
    }

    /// Dispose this estate's key from the Keychain. Called by the estate-remove
    /// path so the key never outlives the data it protects. Idempotent: a
    /// missing item is success, not an error.
    public func deleteKey() throws {
        let status = backend.deleteItem(service: service, account: account, accessGroup: accessGroup)
        switch status {
        case errSecSuccess, errSecItemNotFound:
            return
        case let other:
            throw StorageError.backendError(underlying: "keychain: SecItemDelete failed (\(other))")
        }
    }

    /// Store a key that already exists for this estate under this account:
    /// the relocation path, when an estate file moves and its key must follow
    /// it to the account of the new path. Refuses a wrong-length key and an
    /// account that already holds an item, so a relocation can never
    /// overwrite a live key. Not the minting path: an open loads the existing
    /// key with `loadKey()`, and only first-time setup creates one, with
    /// `createFirstKey(inDirectory:)`.
    public func storeKey(_ key: Data) throws {
        guard key.count == Self.keyByteCount else {
            throw StorageError.backendError(
                underlying: "keychain: refusing to store a key of \(key.count) bytes (expected \(Self.keyByteCount))")
        }
        switch addKey(key) {
        case errSecSuccess:
            return
        case errSecDuplicateItem:
            throw StorageError.backendError(underlying: "keychain: an item already exists for this estate account")
        case let status:
            throw StorageError.backendError(underlying: "keychain: SecItemAdd failed (\(status))")
        }
    }

    /// Return the existing key if one has been minted, or nil if no key exists
    /// for this estate. Never creates a new key — a nil return means the estate
    /// has no Keychain entry, not that one was generated and discarded. Callers
    /// that need read-without-mint semantics (e.g. inspection tools that must not
    /// create key material as a side effect of opening an estate) use this method
    /// instead of `loadOrCreateKey(inDirectory:)`.
    public func loadExistingKey() throws -> Data? {
        try readKey()
    }
}
#endif
