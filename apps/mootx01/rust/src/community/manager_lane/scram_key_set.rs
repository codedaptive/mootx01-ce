//! `ScramKeySet`: the three SCRAM-SHA-256 keys of one salted password.
//!
//! No test file of its own: a plain record with no behaviour; its Debug is
//! redacted, and scram_keys_tests.rs reaches every field.

use std::fmt;

/// `ClientKey`, `StoredKey` and `ServerKey` (RFC 5802 § 3).
pub(super) struct ScramKeySet {
    pub(super) client_key: [u8; 32],
    pub(super) stored_key: [u8; 32],
    pub(super) server_key: [u8; 32],
}

/// Names the type only: every field is a key.
impl fmt::Debug for ScramKeySet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ScramKeySet").finish_non_exhaustive()
    }
}
