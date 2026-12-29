// KeychainKeyStore+Load.swift
//
// Loading an estate's key, and creating its first key.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

extension KeychainKeyStore {
    /// Load this estate's existing key; never creates one (R-12 K-4, K-8).
    /// The open path calls this. Any Keychain result other than success is a
    /// hard stop with a fix-it error, `errSecItemNotFound` included: an
    /// encrypted estate whose key is missing must not get a new key, which
    /// could never open it. A stored item of the wrong length is a hard stop
    /// too. Throws `StorageError.backendUnavailable(reason:)` carrying the
    /// fix-it text.
    public func loadKey() throws -> Data {
        switch copyKey() {
        case .success(let key):
            return key
        case .notFound:
            throw StorageError.backendUnavailable(reason: Self.missingKeyFixIt(service: service, account: account))
        case .malformed:
            throw StorageError.backendUnavailable(reason: Self.malformedKeyFixIt(service: service, account: account))
        case .failed(let status):
            throw StorageError.backendUnavailable(
                reason: Self.keychainFailureFixIt(status: status, service: service, account: account))
        }
    }

    /// Create this estate's FIRST key (R-12 K-4). Generates 32 bytes from the
    /// system CSPRNG, stores them (after-first-unlock, this-device-only) and
    /// returns them. Creates only when the Keychain answers `errSecItemNotFound`.
    /// An existing item throws `StorageError.duplicateKey(table: "keychain", key: account)`
    /// (K-1: a key that exists is never regenerated); any other Keychain status,
    /// including a concurrent creator winning the add, is a hard stop
    /// (`backendUnavailable`, fix-it text).
    ///
    /// Does not scan for an encrypted estate: this form has no directory, so a
    /// key minted here is not checked against any estate it would open. It is
    /// called by GeniusLocusKit's EstateOpenPosture. Use
    /// `createFirstKey(inDirectory:)` when an estate directory is available.
    public func createFirstKey() throws -> Data {
        try mintFirstKey(beforeMint: {})
    }

    /// Create this estate's FIRST key, refusing to mint over an encrypted estate
    /// (R-78). `directory` is the estate's own directory: the one holding the
    /// estate file.
    ///
    /// The existing-item check runs first, exactly as in `createFirstKey()`: an
    /// existing item throws `duplicateKey` and the directory is not consulted.
    /// Only on the mint branch, before any random bytes are drawn, the directory
    /// is scanned with the published `EstateEncryptionMigrator.encryptedEstate(in:)`.
    /// An encrypted estate there throws `backendUnavailable` with the fix-it that
    /// tells the operator to restore the Keychain item, and nothing is written. A
    /// scan that cannot list the directory throws `backendUnavailable` carrying the
    /// listing failure, so no key is made on a directory that could not be read.
    /// A failed process initialisation in the manifest check throws
    /// `StorageError.sqliteInitializeFailed(rc:)` instead, with no key minted
    /// (R-272). A directory that does not exist holds no estate, and the key is minted.
    public func createFirstKey(inDirectory directory: URL) throws -> Data {
        try mintFirstKey(beforeMint: { try refuseEncryptedEstate(in: directory) })
    }
}
#endif
