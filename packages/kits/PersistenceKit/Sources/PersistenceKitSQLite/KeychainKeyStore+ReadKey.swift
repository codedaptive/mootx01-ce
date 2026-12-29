// KeychainKeyStore+ReadKey.swift
//
// One Keychain read of the estate key, as a result or a throwing read.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

extension KeychainKeyStore {
    // MARK: - Internals

    /// The outcome of one Keychain read, kept apart so `loadKey` and the
    /// `createFirstKey` family can tell "no item" from every other status.
    enum CopyResult {
        case success(Data)
        case notFound
        case malformed
        case failed(OSStatus)
    }

    func copyKey() -> CopyResult {
        let (status, data) = backend.copyItem(service: service, account: account, accessGroup: accessGroup)
        switch status {
        case errSecSuccess:
            guard let data, data.count == Self.keyByteCount else { return .malformed }
            return .success(data)
        case errSecItemNotFound:
            return .notFound
        default:
            return .failed(status)
        }
    }

    func readKey() throws -> Data? {
        let (status, data) = backend.copyItem(service: service, account: account, accessGroup: accessGroup)
        switch status {
        case errSecSuccess:
            guard let data, data.count == Self.keyByteCount else {
                throw StorageError.backendError(
                    underlying: "keychain: stored key is malformed (wrong length)")
            }
            return data
        case errSecItemNotFound:
            return nil
        case let other:
            throw StorageError.backendError(underlying: "keychain: SecItemCopyMatching failed (\(other))")
        }
    }
}
#endif
