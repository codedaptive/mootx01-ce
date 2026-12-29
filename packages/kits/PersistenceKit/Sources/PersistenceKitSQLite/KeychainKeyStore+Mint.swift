// KeychainKeyStore+Mint.swift
//
// Minting a key, the two mint families, the R-78 scan and the item add.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

extension KeychainKeyStore {
    /// The outcome of one mint attempt: a new item holding 32 random bytes, or the
    /// reason the attempt stopped. Each public mint family maps these to its own
    /// errors, so each keeps the error behaviour it had before the directory forms.
    private enum MintResult {
        case minted(Data)
        case randomFailed(OSStatus)
        case duplicate
        case addFailed(OSStatus)
    }

    /// Draw 32 bytes from the system CSPRNG and store them as this account's item.
    /// Only the mint families call this, and only after they have checked that no
    /// item exists and any pre-mint check has passed.
    private func mint() -> MintResult {
        var key = Data(count: Self.keyByteCount)
        let rc = key.withUnsafeMutableBytes { buf in
            SecRandomCopyBytes(kSecRandomDefault, Self.keyByteCount, buf.baseAddress!)
        }
        guard rc == errSecSuccess else {
            return .randomFailed(rc)
        }
        switch addKey(key) {
        case errSecSuccess:
            return .minted(key)
        case errSecDuplicateItem:
            return .duplicate
        case let status:
            return .addFailed(status)
        }
    }

    /// The `createFirstKey` family. The existing-item check runs first; then
    /// `check` runs (the directory scan, for the `inDirectory:` form); then the
    /// mint. An existing item, or a concurrent creator that wins the add, is
    /// `duplicateKey`. Any other Keychain status is `backendUnavailable`.
    func mintFirstKey(beforeMint check: () throws -> Void) throws -> Data {
        switch copyKey() {
        case .success, .malformed:
            throw StorageError.duplicateKey(table: "keychain", key: account)
        case .failed(let status):
            throw StorageError.backendUnavailable(
                reason: Self.keychainFailureFixIt(status: status, service: service, account: account))
        case .notFound:
            break
        }
        try check()
        switch mint() {
        case .minted(let key):
            return key
        case .randomFailed(let rc):
            throw StorageError.backendUnavailable(reason: "keychain: SecRandomCopyBytes failed (\(rc)); no key was created")
        case .duplicate:
            // Another process created the first key between the check and the
            // add. Its key is the estate's key; this call made none.
            throw StorageError.duplicateKey(table: "keychain", key: account)
        case .addFailed(let status):
            throw StorageError.backendUnavailable(
                reason: Self.keychainFailureFixIt(status: status, service: service, account: account))
        }
    }

    /// The `loadOrCreateKey` family. An existing item is returned first; then
    /// `check` runs (the directory scan, for the `inDirectory:` form); then the
    /// mint. A concurrent creator that wins the add is adopted, so all callers
    /// agree on one key.
    func loadOrMintKey(beforeMint check: () throws -> Void) throws -> Data {
        if let existing = try readKey() {
            return existing
        }
        try check()
        switch mint() {
        case .minted(let key):
            return key
        case .randomFailed(let rc):
            throw StorageError.backendError(underlying: "keychain: SecRandomCopyBytes failed (\(rc))")
        case .duplicate:
            // Another process created it first; adopt theirs so all callers agree.
            guard let won = try readKey() else {
                throw StorageError.backendError(underlying: "keychain: duplicate add but item absent")
            }
            return won
        case .addFailed(let status):
            throw StorageError.backendError(underlying: "keychain: SecItemAdd failed (\(status))")
        }
    }

    /// The R-78 scan on the mint branch. Throws `backendUnavailable` when the
    /// directory holds an encrypted estate, and when the scan cannot list the
    /// directory: a directory that could not be read is never taken as "no
    /// estate here". A failed process initialisation in the manifest check
    /// throws `StorageError.sqliteInitializeFailed(rc:)` (R-272); every other
    /// scan error stays `backendUnavailable` with its description unchanged.
    /// Returns normally when the directory holds no encrypted estate, which
    /// includes a directory that does not exist.
    func refuseEncryptedEstate(in directory: URL) throws {
        let estate: String?
        do {
            estate = try EstateEncryptionMigrator.encryptedEstate(in: directory)
        } catch EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(let rc) {
            throw StorageError.sqliteInitializeFailed(rc: rc)
        } catch {
            throw StorageError.backendUnavailable(reason: String(describing: error))
        }
        if let estate {
            throw StorageError.backendUnavailable(
                reason: Self.encryptedEstateFixIt(service: service, account: account, estate: estate, directory: directory))
        }
    }

    func addKey(_ key: Data) -> OSStatus {
        backend.addItem(service: service, account: account, accessGroup: accessGroup, data: key)
    }
}
#endif
