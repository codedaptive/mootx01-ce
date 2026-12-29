// RowCryptoTests+ProviderSwap.swift
// RowCryptoTests: section 3, the AeadProvider swap-proof tests.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite

extension RowCryptoTests {

    // ───────────────────────────────────────────────────────────────
    // Section 3 — AeadProvider swap-proof test
    //
    // This test demonstrates that a future FedRAMP/FIPS-validated AEAD
    // provider is drop-in: it conforms to AeadProvider, is injected at the
    // `provider:` parameter of RowCrypto.encrypt/decrypt, and the storage
    // call sites (SQLiteBackend.encryptedForWrite / decryptedForRead) are
    // NOT touched. The test double is XorTestDoubleAeadProvider (Support/RowCryptoXorProviderFixtures.swift).
    // ───────────────────────────────────────────────────────────────

    /// Injecting an alternate AeadProvider through RowCrypto proves the swap
    /// seam: encrypt and decrypt delegate to the provider without any change
    /// to RowCrypto's interface or to storage call sites.
    @Test func aeadProviderSwapProofRoundTrip() throws {
        let altProvider = XorTestDoubleAeadProvider()
        let plaintext = Data("FedRAMP swap-ready".utf8)

        // Encrypt through RowCrypto with the test-double provider.
        let ciphertext = try RowCrypto.encrypt(plaintext, key: key, provider: altProvider)

        // Ciphertext is not the plaintext.
        #expect(ciphertext != plaintext)

        // Decrypt through RowCrypto with the same provider round-trips correctly.
        let recovered = try RowCrypto.decrypt(ciphertext, key: key, provider: altProvider)
        #expect(recovered == plaintext)
    }

    /// Ciphertext produced by the test-double provider cannot be decrypted
    /// by the default CryptoKit provider — providers are not interchangeable
    /// on the same ciphertext (correct: different algorithm, different layout).
    @Test func aeadProviderSwapCiphertextIsProviderSpecific() throws {
        let altProvider = XorTestDoubleAeadProvider()
        let plaintext = Data("provider isolation".utf8)
        let ciphertext = try RowCrypto.encrypt(plaintext, key: key, provider: altProvider)

        // The default provider (CryptoKit) cannot decrypt the test-double's
        // output — the layout is different (2-byte header vs 28-byte header).
        #expect(throws: (any Error).self) {
            // Default provider = CryptoKit; the XOR payload looks like a
            // truncated nonce+tag to CryptoKit and throws.
            try RowCrypto.decrypt(ciphertext, key: key)
        }
    }
}
