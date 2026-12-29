// kernel_simd.rs
//
// Portable-SIMD kernel: `std::simd::u64x4` lanes for OR-reduce,
// Hamming distance, top-K, SimHash, count-fold and batched float SimHash.
// This module supplies the `Simd` kind that `for_current_platform()` selects
// on aarch64 with simd-nightly (docs/reference/SUBSTRATEKERNEL_SPEC.md §5.3).
// The selection order lives in kernel/selection_priority.rs as `SELECTION_PRIORITY`.
//
// Uses Rust's nightly `std::simd::u64x4` for the 256-bit lanes. On
// aarch64 the lane operations are expected to lower to NEON. No test
// inspects the generated code, so that lowering is an expectation,
// not a checked property.
//
// Cookbook § 4.4 defines the portable kernel layer; § 17.5 gives the
// bandwidth model that these bandwidth-bound ops are sized against.
//
// SimdKernel overrides popcount64, Hamming distance (single and
// batched), top-K, OR-reduce (single and batched), count-fold, and
// SimHash (the single block delegates to the scalar reference; the
// batched form uses vertical SIMD over hyperplanes, see
// `simhash_block_batch`). It overrides `float_simhash_project_batch`
// with vertical SIMD over hyperplanes from FLOAT_SIMHASH_BATCH_CROSSOVER
// vectors up. The single-vector `float_simhash_project` inherits the
// scalar trait default.
//
// This module is compiled only when the `simd-nightly` Cargo
// feature is enabled (and a nightly toolchain is in use).
// Stable builds skip it entirely; `KernelKind::Simd` exists but
// falls through to `ScalarKernel`.
//
// Conformance: every method must produce output byte-identical to
// `ScalarKernel` for the same inputs. The tests in kernel_simd/tests.rs compare count-fold,
// top-K and batched SimHash with ScalarKernel: `simd_count_fold_*`,
// `simd_hamming_top_k_*` and `simd_simhash_block_batch_*`. The batched float
// projection is compared with ScalarKernel bit for bit in
// tests/float_simhash_batch.rs. The dispatcher
// tests in kernel/tests.rs compare OR-reduce and Hamming distance with ScalarKernel
// through `for_current_platform()`, which reaches SimdKernel only on aarch64
// with simd-nightly. kernel/tests.rs also compares count-fold
// (`count_fold_conformance_across_kernels`) through `of_kind(KernelKind::Simd)`,
// which reaches SimdKernel on any architecture with simd-nightly. The external
// harness under docs/validation/substrate_math_performance/test-harness is
// outside this crate and is not run by its tests.

#![cfg(feature = "simd-nightly")]

use std::simd::{f32x4, u64x4};
use substrate_types::count_vector::CountVector256;

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::float_simhash_planes::FloatSimHashPlanes;
use substrate_types::hyperplane::HyperplaneFamily;
use crate::kernel::SubstrateKernel;

mod simd_kernel;
mod simd_kernel_impl;
mod float_simhash_batch_crossover;
mod build_float_plane_layout;
mod project_with_layout;

// ----- Packed family layout + SIMD inner loop

mod packed_family;
mod packed_family_impl;
mod simhash_block_simd;

mod default_for_simd_kernel;
mod substrate_kernel_for_simd_kernel;

pub use simd_kernel::SimdKernel;
pub use float_simhash_batch_crossover::FLOAT_SIMHASH_BATCH_CROSSOVER;

#[cfg(test)]
mod tests;
