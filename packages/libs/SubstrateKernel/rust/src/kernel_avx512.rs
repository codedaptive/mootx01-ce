// kernel_avx512.rs
//
// ═══════════════════════════════════════════════════════════════════
// AVX-512 PATH (explicit selection only)
//
// `PortableKernel::for_current_platform()` never returns this kernel.
// `PortableKernel::of_kind(KernelKind::Avx512)` returns it only on CPUs
// with avx512f + avx512vpopcntdq; otherwise it returns ScalarKernel.
// Direct construction is also safe: every Hamming method checks CPUID.
// The Avx512 label covers Hamming only; other ops remain scalar/default.
//
// Scalar is the reference oracle. Making this backend the default would need
// a measured speed-up over `ScalarKernel` on AVX-512 VPOPCNTDQ hardware at the
// estate sizes. This crate records no such measurement, and it cannot take one
// on Apple Silicon (no AVX-512).
//
// SCALAR IS THE ORACLE. If `Avx512HammingKernel` ever produces a
// different result from `ScalarKernel` for the same input, that is a
// bug in the AVX-512 path — not a reason to update the scalar path.
// ═══════════════════════════════════════════════════════════════════
//
// Algorithm: VPOPCNTQ bulk Hamming-NN (cookbook § 8.2 + § 17.5)
//
// Hamming distance of two 256-bit fingerprints = popcount of their
// XOR. That is: for each of the 4 × 64-bit blocks, XOR and count
// set bits; sum the four per-block counts.
//
//   scalar:  (a.b0 ^ b.b0).count_ones()
//           + (a.b1 ^ b.b1).count_ones()
//           + ...
//
// The AVX-512 VPOPCNTDQ extension adds `VPOPCNTQ` (_mm512_popcnt_epi64),
// which computes popcount independently for each of 8 × 64-bit lanes
// in a 512-bit register. This means we can process 8 × 256-bit
// candidate fingerprints in 4 VPOPCNTQ instructions:
//
//   1. Collect candidate.block_j for j=0..4 across 8 candidates
//      into four __m512i registers (8 × 64-bit lanes each).
//   2. XOR each 512-bit register with the probe.block_j broadcast.
//      → _mm512_xor_epi64 (AVX-512F)
//   3. Apply VPOPCNTQ to each block register.
//      → _mm512_popcnt_epi64 (AVX-512VPOPCNTDQ)
//   4. Sum the four block popcount registers lane-wise.
//      → _mm512_add_epi64 (AVX-512F)
//   5. Store the 8 summed distances from the 512-bit total register.
//      → _mm512_storeu_si512 (AVX-512F)
//
// Correctness: VPOPCNTQ is defined by Intel as the exact bit-count
// of each 64-bit lane (same as Rust's `u64::count_ones()`). XOR and
// integer addition are exact. The result is therefore bit-identical
// to the scalar reference for every possible input.
//
// Tail candidates (when the count is not a multiple of 8) fall back
// to scalar XOR + count_ones — also bit-identical.
//
// This file compiles only on x86_64 (see `lib.rs` module declaration).
// On aarch64 and other platforms, the entire module is absent.
// The `is_x86_feature_detected!` runtime guard further ensures the
// VPOPCNTQ code paths are never called on x86_64 CPUs that lack the
// avx512vpopcntdq extension.
//
// ── CPUID Safety Invariant ───────────────────────────────────────────
//
// The `#[target_feature(enable = "avx512f,avx512vpopcntdq")]` attribute on
// the two `pub(super) unsafe fn` in the child files below tells the compiler to EMIT the AVX-512
// machine instructions for those function bodies. This is a COMPILE-TIME
// directive only — it does NOT prevent the instructions from being
// executed on a CPU that lacks the extension. Executing AVX-512
// intrinsics on a CPU without `avx512f` + `avx512vpopcntdq` is
// undefined behaviour and results in a SIGILL fault at runtime.
//
// `is_x86_feature_detected!` is the RUNTIME SAFETY PRECONDITION:
//
//   `Avx512HammingKernel::has_avx512_vpopcntdq()` calls
//   `is_x86_feature_detected!("avx512f")` and
//   `is_x86_feature_detected!("avx512vpopcntdq")`. These macro calls
//   perform a CPUID check on the first invocation; std caches the result
//   process-wide. Every Hamming method that dispatches to an unsafe inner function
//   calls `has_avx512_vpopcntdq()` FIRST. If it returns false, the method
//   falls back to the scalar path and the unsafe function is never called.
//
//   safe caller:
//     if Self::has_avx512_vpopcntdq() {  ← runtime CPUID gate
//         unsafe { avx512_hamming_... }   ← only reached when safe
//     } else {
//         scalar fallback                 ← no intrinsics, no SIGILL
//     }
//
// Invariant: AVX-512 intrinsics in this module are NEVER called without a
// preceding positive `has_avx512_vpopcntdq()` check. Preserving this
// invariant is mandatory when adding new methods to `Avx512HammingKernel`.
// ─────────────────────────────────────────────────────────────────────────

#![cfg(target_arch = "x86_64")]

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hyperplane::HyperplaneFamily;
use crate::kernel::{SubstrateKernel, KernelKind};

// ---- AVX-512 inner implementations ----
//
// These functions are `unsafe` because they require the CPU to support
// the `avx512f` and `avx512vpopcntdq` target features. The safe
// `SubstrateKernel` impl (in the child file below) checks `has_avx512_vpopcntdq()`
// (which calls `is_x86_feature_detected!`) before every call to verify
// the requirement is met.
//
// The `#[target_feature(enable = "...")]` attribute tells the compiler
// to emit code that assumes the listed CPU features are available.
// Without it, the compiler would not be allowed to emit `VPOPCNTQ`
// instructions even inside an `unsafe` block.
mod avx512_hamming_distance_256;
mod avx512_hamming_distance_batch;

// ---- Public struct ----

mod avx512_hamming_kernel;
mod avx512_hamming_kernel_impl;
mod default_for_avx512_hamming_kernel;
mod substrate_kernel_for_avx512_hamming_kernel;

pub use avx512_hamming_kernel::Avx512HammingKernel;

// ---- In-module unit tests ----
//
// These run on any x86_64 host (the whole module is x86_64-only).
// They construct Avx512HammingKernel directly, exercising the guarded scalar
// path when VPOPCNTDQ is absent, and confirm its Hamming-family `kind()` label.
//
// `tests/avx512_hamming_conformance.rs` also checks direct single-pair, batch
// and top-K calls. Its dispatcher comparisons use ScalarKernel without the
// feature. The ignored hardware test requires runtime CPUID confirmation
// and compares the VPOPCNTQ path to scalar; without the feature it fails.

#[cfg(test)]
mod tests;
