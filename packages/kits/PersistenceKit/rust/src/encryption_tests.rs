//! Tests for the at-rest encryption module.
//!
//! Sections (1 in `estate_encryption_config`, 2 to 4 in `aes_gcm_aead_provider`):
//!   1. EstateEncryptionConfig construction.
//!   2. AES-GCM-256 Known-Answer Test (NIST-aligned vector) — proves
//!      `AesGcmAeadProvider` implements standard AES-GCM-256 correctly.
//!      The vector is the same key/nonce/plaintext as the shared KAT, so the
//!      envelope is cross-decryptable between the ports.
//!   3. Round-trip and tamper-detection tests for AesGcmAeadProvider.
//!   4. AeadProvider swap-proof test — injects a test-double provider
//!      through RowCrypto WITHOUT changing any RowCrypto or storage call
//!      site, proving a future FedRAMP provider is drop-in.
//!
//! The other children test the row-crypto seam and its content/keyID guard:
//! `mode2_text_read_tests`, `ssc_facts_seam`, `table_aware_seam`,
//! `keyid_is_not_proof_of_encryption` and `protected_map_coverage`.

use crate::encryption::{
    AeadProvider, AesGcmAeadProvider, EncryptionMode, EstateEncryptionConfig, RowCrypto,
};

mod support;
use support::*;

mod estate_encryption_config;
mod aes_gcm_aead_provider;
mod mode2_text_read_tests;
mod ssc_facts_seam;
mod table_aware_seam;
#[cfg(test)]
mod keyid_is_not_proof_of_encryption;
mod protected_map_coverage;
