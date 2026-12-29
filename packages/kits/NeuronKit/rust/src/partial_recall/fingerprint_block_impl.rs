// partial_recall/fingerprint_block_impl.rs
//
// Inherent impl of `FingerprintBlock`.

use super::FingerprintBlock;

impl FingerprintBlock {
    /// The raw `u8` block index, matching the corresponding `BLOCK_*`
    /// constant. Use this when building the `HashSet<u8>` for `partial_recall`.
    pub fn as_block_index(self) -> u8 {
        self as u8
    }
}
