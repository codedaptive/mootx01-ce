// Typed block-selection mask for Fingerprint256 Hamming distance.
//
// The four blocks correspond to the cookbook §3 factorization:
//
//   block0 — Bitmap-LSH       (§3.2)
//   block1 — Lattice-LSH      (§3.3)
//   block2 — Lineage+Temporal (§3.4)
//   block3 — Channel+Source   (§3.5)
//
// The raw u8 constants in hamming/block_masks.rs (BLOCK_0..BLOCK_3, ALL_BLOCKS)
// encode the same bit patterns; `BlockMask::ALL.bits()` equals
// `hamming::ALL_BLOCKS` (0b1111).

mod block_mask;
mod block_mask_impl;
mod bit_or_for_block_mask;
mod bit_and_for_block_mask;
mod bit_or_assign_for_block_mask;
mod bit_and_assign_for_block_mask;

pub use block_mask::BlockMask;

#[cfg(test)]
mod tests;
