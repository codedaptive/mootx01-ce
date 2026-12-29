//! Fixtures shared by the `sensitivity_hashes` tests.

use super::constants::{HASH_LEN, SALT_LEN};
use super::tier_hash::TierHash;

pub(super) fn pair(salt: u8, hash: u8) -> TierHash {
    TierHash { salt: [salt; SALT_LEN], hash: [hash; HASH_LEN] }
}
