//! substrate-kernel — the SubstrateLib kernel layer.
//!
//! Hardware-dispatched fast paths. `ScalarKernel` (in this crate's
//! `kernel` module) is the oracle; all other kernels must produce
//! bit-identical output for the same inputs (conformance-gated).
//!
//! Currently hosts:
//!   - `kernel` — the SubstrateKernel trait + ScalarKernel and the
//!     PortableKernel dispatch entry point
//!   - `kernel_simd` — portable SIMD fast paths (nightly feature-gated)
//!   - `kernel_avx512` — AVX-512 VPOPCNTQ Hamming-NN backend (x86_64
//!     only; explicit `of_kind(KernelKind::Avx512)` requests select it
//!     only with avx512f + avx512vpopcntdq, otherwise ScalarKernel)
//!   - `bit_field`, `hamming_nn`, `sha256`, `hkdf`, `float_vec_ops` —
//!     hot-path primitives shared by every kit
//!   - `pbkdf2` — RFC 8018 PBKDF2-HMAC-SHA256 key derivation over `hkdf`'s
//!     HMAC; deliberately slow, not a hot path
//!   - `int8_vec` — symmetric per-vector int8 quantisation for encoder
//!     span vectors
//!
//! `PortableKernel::for_current_platform()` walks the selection list
//! (`SimdKernel`, then `ScalarKernel`) and keeps the first kind that is
//! available and admitted. `SimdKernel` is available with `simd-nightly` and
//! admitted on aarch64 only, so the result is `SimdKernel` on aarch64 with
//! `simd-nightly` and `ScalarKernel` otherwise.
//! The AVX-512 backend (`kernel_avx512`) is built for x86_64. Explicit
//! `PortableKernel::of_kind(KernelKind::Avx512)` requests select it only with
//! avx512f + avx512vpopcntdq; otherwise they return ScalarKernel. The Avx512
//! label covers Hamming only. `for_current_platform()` never selects it.

#![allow(dead_code)]
#![allow(clippy::needless_return)]
#![allow(clippy::too_many_arguments)]
#![cfg_attr(feature = "simd-nightly", feature(portable_simd))]

pub mod kernel;
#[cfg(feature = "simd-nightly")]
pub mod kernel_simd;
// AVX-512 VPOPCNTQ Hamming-NN backend (x86_64 only). The explicit selector
// returns it only with avx512f + avx512vpopcntdq, otherwise ScalarKernel.
// Direct construction is CPUID-guarded; default selection never chooses it.
#[cfg(target_arch = "x86_64")]
pub mod kernel_avx512;

pub mod bit_field;
pub mod hamming_nn;
pub mod sha256;
// RFC 5869 HKDF-SHA256, built over sha256::hash. Grant scope-key derivation
// depends on it and is conformance-gated on fixed vectors.
pub mod hkdf;
// RFC 8018 PBKDF2-HMAC-SHA256, built over hkdf::hmac. Checked against fixed
// vectors (RFC 7914 §11 among them) in tests/pbkdf2_vectors.rs.
pub mod pbkdf2;
// Scalar float-vector ops (L2 norm, L2 normalise, dot, cosine): the canonical
// IEEE-754 scalar implementations. Higher crates call these, never reimplement inline.
pub mod float_vec_ops;
// Symmetric per-vector int8 quantisation (quantize, dequantize, dot_query)
// for encoder span vectors. `q` and `scale` are bit-for-bit conformance-gated
// on the shared fixture packages/kits/SynapseKit/Tests/Fixtures/encoder/int8_vectors.json.
// SynapseKit's Rust and Swift twins load that fixture; this crate's tests do not.
pub mod int8_vec;

pub use kernel::*;

// Read from Cargo.toml's `version` at compile time, so the crate version and
// this constant cannot drift apart.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
