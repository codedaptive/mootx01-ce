//! Shared helpers of the encryption tests: the swap-proof test double, the KAT hex decoder, a fresh key, and the protected-map value rows.

use crate::encryption::AeadProvider;
use crate::sqlite::protected_cols_for_table;
use crate::types::TypedValue;
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────────────────
// Test-double provider (swap-proof test only)
// ─────────────────────────────────────────────────────────────────────────────

/// A minimal AeadProvider that XORs with the first key byte — not
/// cryptographically secure, but sufficient to prove the seam works:
/// the test double round-trips and RowCrypto never hard-codes the algorithm.
pub(super) struct XorTestDoubleAeadProvider;

impl AeadProvider for XorTestDoubleAeadProvider {
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>, String> {
        // Layout: [1-byte nonce][1-byte tag][XOR-encrypted payload]
        let key_byte = key.first().copied().unwrap_or(0x00);
        let mut out = vec![0xAAu8, 0xBBu8]; // simulated nonce + tag
        out.extend(plaintext.iter().map(|b| b ^ key_byte));
        Ok(out)
    }

    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>, String> {
        if ciphertext.len() < 2 {
            return Err("XorDoubleProvider: envelope too short".into());
        }
        let key_byte = key.first().copied().unwrap_or(0x00);
        // Strip the 2-byte simulated header, XOR-decrypt the rest.
        Ok(ciphertext[2..].iter().map(|b| b ^ key_byte).collect())
    }
}

pub(super) fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

pub(super) fn fresh_key() -> Vec<u8> {
    use aes_gcm::aead::{KeyInit, OsRng};
    use aes_gcm::Aes256Gcm;
    Aes256Gcm::generate_key(&mut OsRng).to_vec()
}

/// A distinct plaintext per column, so a passing test cannot be passing
/// because two columns happened to hold the same bytes.
pub(super) fn plaintext_for(column: &str) -> String {
    format!("plaintext body of {column}")
}

/// A value map carrying every protected column of `table`, plus an
/// unprotected `id` that must ride through untouched.
pub(super) fn row_for(table: &str) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("row-1".to_string()));
    for column in protected_cols_for_table(table) {
        values.insert(
            (*column).to_string(),
            TypedValue::Text(plaintext_for(column)),
        );
    }
    values
}
