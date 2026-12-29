// Hamming distance over Fingerprint256 per cookbook § 8.2.
//
// Hamming distance is the substrate's primary structural-
// similarity primitive. For two 256-bit fingerprints A and B,
// the distance is the number of bit positions where they differ.
// Implemented as XOR followed by popcount, summed across blocks.
//
// Per-block Hamming answers a more targeted question: limiting
// the distance to specific blocks (the `blocks` parameter) gives
// distance over just the bitmap aspect, just the lattice aspect,
// or any subset. This is what `recall_partial_match` (cookbook
// § 11.10) exploits.

#[cfg(test)]
use crate::fingerprint256::Fingerprint256;

mod block_masks;
mod distance;
mod similarity;

pub use block_masks::{ALL_BLOCKS, BLOCK_0, BLOCK_1, BLOCK_2, BLOCK_3};
pub use distance::distance;
pub use similarity::similarity;

// Performance notes
//
// The natural implementation is four XORs + four popcounts per
// pair (the ~5 ns per pair figure is an estimate, not measured in
// this crate). For top-K search over 1M rows the bottleneck is
// memory bandwidth (read 1M × 32 bytes = 32 MB); the cookbook § 17.5
// bandwidth floor for that scan is ~500 µs. The § 17.1 budget is
// 100 µs; § 17.6.2 gives the reconciliation.
//
// The kernel layer is SubstrateKernel's `PortableKernel`. Backend selection
// (`for_current_platform()` over `SELECTION_PRIORITY`) is specified in
// SUBSTRATEKERNEL_SPEC § 5.3.
// This scalar reference is authoritative: every backend MUST produce
// the same integer output for every input pair.

#[cfg(test)]
mod tests;
