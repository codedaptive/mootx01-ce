// RowCryptoXorProviderFixtures.swift
// RowCryptoTests setup: the XOR test-double AeadProvider.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite

// MARK: – Test double provider (used only in the swap-proof test)

/// A minimal AeadProvider that XORs with a fixed byte pattern — not
/// cryptographically secure, but sufficient to prove the seam works:
/// the test double round-trips and RowCrypto never hard-codes the
/// algorithm. Injected via the `provider:` parameter; the storage call
/// sites (SQLiteBackend) are not touched.
struct XorTestDoubleAeadProvider: AeadProvider {
    // 1-byte "nonce" prefix (simulates the mandatory nonce header).
    private let nonceByte: UInt8 = 0xAA
    // 1-byte "tag" (authentication tag simulation).
    private let tagByte: UInt8 = 0xBB

    func encrypt(_ plaintext: Data, key: Data) throws -> Data {
        // Layout: [1-byte nonce][1-byte tag][XOR-encrypted payload]
        var out = Data([nonceByte, tagByte])
        let keyByte = key.first ?? 0x00
        for byte in plaintext {
            out.append(byte ^ keyByte)
        }
        return out
    }

    func decrypt(_ ciphertext: Data, key: Data) throws -> Data {
        guard ciphertext.count >= 2 else {
            throw StorageError.backendError(underlying: "XorDoubleProvider: envelope too short")
        }
        // Strip the 2-byte header (nonce + tag), XOR-decrypt the rest.
        let payload = ciphertext.dropFirst(2)
        let keyByte = key.first ?? 0x00
        return Data(payload.map { $0 ^ keyByte })
    }
}
