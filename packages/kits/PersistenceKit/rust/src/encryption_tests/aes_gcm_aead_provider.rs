// codechi:test zit
//! `AesGcmAeadProvider` and the `AeadProvider` seam: the NIST KAT, round trips, tamper detection, and the swap proof.

use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Section 2 — NIST AES-GCM-256 Known-Answer Test
//
// Vector: the "feffe9" key/nonce pattern from the NIST GCM reference publications.
// Proves this implementation produces standard AES-GCM-256 output.
//
// NOTE on the ciphertext layout difference: `aes-gcm` returns ct||tag but
// our wire format is nonce||tag||ct. The KAT tests against `aes-gcm`'s
// raw output (before our rearrangement) to avoid coupling to the wire
// framing and to keep the assertion on the algorithm itself.
// ─────────────────────────────────────────────────────────────────────────────


#[test]
fn nist_aes_gcm_256_known_answer_test() {
    use aes_gcm::{
        aead::{Aead, KeyInit},
        Aes256Gcm, Key, Nonce,
    };

    // NIST "feffe9" reference pattern.
    // Key (256-bit / 32 bytes):
    let key_bytes = hex("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308");
    // Nonce (96-bit / 12 bytes):
    let nonce_bytes = hex("cafebabefacedbaddecaf888");
    // Plaintext (128-bit / 16 bytes):
    let pt = hex("d9313225f88406e5a55909c5aff5269a");
    // Expected ciphertext (16 bytes, no AAD, from NIST SP 800-38D appendix):
    let expected_ct = hex("522dc1f099567d07f47f37a32a84427d");
    // Expected tag (128-bit GCM auth tag):
    let expected_tag = hex("7ea353da7e9241a1d90d693a4954186b");

    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // `aes-gcm` encrypt returns ct||tag (tag appended last).
    let ct_with_tag = cipher.encrypt(nonce, pt.as_slice()).expect("KAT encrypt");
    let ct_len = ct_with_tag.len().saturating_sub(16);
    let (ct_bytes, tag_bytes) = ct_with_tag.split_at(ct_len);

    assert_eq!(
        ct_bytes, expected_ct.as_slice(),
        "KAT: ciphertext mismatch — aes-gcm crate is not producing standard AES-GCM-256"
    );
    assert_eq!(
        tag_bytes, expected_tag.as_slice(),
        "KAT: tag mismatch — aes-gcm crate is not producing standard AES-GCM-256"
    );

    // Verify decryption round-trips the KAT vector.
    let recovered = cipher
        .decrypt(nonce, ct_with_tag.as_slice())
        .expect("KAT decrypt");
    assert_eq!(recovered, pt, "KAT: decrypt did not yield original plaintext");
}

// ─────────────────────────────────────────────────────────────────────────────
// Section 3 — AesGcmAeadProvider round-trip, key isolation, tamper detection
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn aes_gcm_provider_round_trip() {
    let provider = AesGcmAeadProvider;
    let key = fresh_key();
    let pt = b"the secret note";
    let ct = provider.encrypt(pt, &key).expect("encrypt");
    assert_ne!(ct.as_slice(), pt.as_slice());
    let recovered = provider.decrypt(&ct, &key).expect("decrypt");
    assert_eq!(recovered.as_slice(), pt.as_slice());
}

#[test]
fn aes_gcm_provider_wrong_key_fails() {
    let provider = AesGcmAeadProvider;
    let key1 = fresh_key();
    let key2 = fresh_key();
    let ct = provider.encrypt(b"isolate me", &key1).expect("encrypt");
    assert!(
        provider.decrypt(&ct, &key2).is_err(),
        "decrypting with a different key must fail"
    );
}

#[test]
fn aes_gcm_provider_tamper_detection() {
    let provider = AesGcmAeadProvider;
    let key = fresh_key();
    let mut ct = provider.encrypt(b"tamper-evident", &key).expect("encrypt");
    // Flip the last byte of the ciphertext payload.
    let last = ct.len() - 1;
    ct[last] ^= 0xFF;
    assert!(
        provider.decrypt(&ct, &key).is_err(),
        "tampered ciphertext must fail authentication"
    );
}

#[test]
fn aes_gcm_provider_stored_format_overhead() {
    let provider = AesGcmAeadProvider;
    let key = fresh_key();
    let pt = b"format check";
    let ct = provider.encrypt(pt, &key).expect("encrypt");
    // Wire format: [12-byte nonce][16-byte tag][ciphertext] = 28 bytes overhead.
    assert_eq!(ct.len(), pt.len() + 12 + 16);
}

#[test]
fn aes_gcm_provider_each_encrypt_uses_fresh_nonce() {
    // Two encryptions of the same plaintext under the same key must produce
    // different nonces (and therefore different ciphertexts). This is the
    // fundamental AES-GCM safety requirement: nonce reuse is prohibited.
    let provider = AesGcmAeadProvider;
    let key = fresh_key();
    let pt = b"nonce uniqueness";
    let ct1 = provider.encrypt(pt, &key).expect("encrypt 1");
    let ct2 = provider.encrypt(pt, &key).expect("encrypt 2");
    // The first 12 bytes are the nonce — they must differ.
    assert_ne!(
        &ct1[..12], &ct2[..12],
        "two encryptions of the same plaintext must use different nonces"
    );
    // Both must round-trip correctly despite different nonces.
    assert_eq!(provider.decrypt(&ct1, &key).unwrap(), pt.as_slice());
    assert_eq!(provider.decrypt(&ct2, &key).unwrap(), pt.as_slice());
}

// ─────────────────────────────────────────────────────────────────────────────
// Section 4 — AeadProvider swap-proof test
//
// Demonstrates that a future FedRAMP/FIPS-validated AEAD provider is
// drop-in: it implements AeadProvider, is injected at the `provider`
// parameter of RowCrypto::encrypt/decrypt, and the storage call sites
// (SQLite backend) are NOT touched.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn aead_provider_swap_proof_round_trip() {
    let provider = XorTestDoubleAeadProvider;
    let key = fresh_key();
    let pt = b"FedRAMP swap-ready";

    // Encrypt through RowCrypto with the test-double provider.
    let ct = RowCrypto::encrypt(pt, &key, &provider).expect("encrypt");
    assert_ne!(ct.as_slice(), pt.as_slice());

    // Decrypt through RowCrypto with the same provider round-trips correctly.
    let recovered = RowCrypto::decrypt(&ct, &key, &provider).expect("decrypt");
    assert_eq!(recovered.as_slice(), pt.as_slice());
}

#[test]
fn aead_provider_swap_ciphertext_is_provider_specific() {
    // Ciphertext from the test-double cannot be decrypted by the default
    // AesGcmAeadProvider (different layout, different algorithm).
    let xor_provider = XorTestDoubleAeadProvider;
    let default_provider = AesGcmAeadProvider;
    let key = fresh_key();
    let ct = RowCrypto::encrypt(b"provider isolation", &key, &xor_provider).expect("encrypt");
    assert!(
        RowCrypto::decrypt(&ct, &key, &default_provider).is_err(),
        "ciphertext from test-double provider must not be decryptable by the default provider"
    );
}
