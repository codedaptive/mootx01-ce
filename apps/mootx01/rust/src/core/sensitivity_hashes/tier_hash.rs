//! One tier's stored credential.

use super::constants::{HASH_LEN, SALT_LEN};

mod methods;

/// One tier's stored credential: a salt and the PBKDF2 hash derived from
/// the owner's password with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierHash {
    pub salt: [u8; SALT_LEN],
    pub hash: [u8; HASH_LEN],
}
