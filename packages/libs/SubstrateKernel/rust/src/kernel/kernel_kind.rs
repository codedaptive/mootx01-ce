// `KernelKind`: the compute backend selector.

/// Compute backend selector for the kernel dispatch layer.
///
/// There is no Metal variant. Metal is an Apple-only system framework and
/// the Rust port targets the non-Apple ecosystem (SUBSTRATEKERNEL_SPEC § 5.3),
/// so cross-port backend-kind comparisons have no Metal kind to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelKind {
    Scalar,
    /// Portable SIMD backend via `std::simd::u64x4`. On aarch64 the
    /// OR-reduce typically compiles to NEON `orr`. The variant exists in
    /// every build; the backend is compiled only with the `simd-nightly`
    /// Cargo feature (SUBSTRATEKERNEL_SPEC § 5.3). Without it,
    /// `of_kind(Simd)` returns `ScalarKernel`.
    Simd,
    /// No Rust kernel. `of_kind(Neon)` returns `ScalarKernel`.
    Neon,
    /// AVX-512 VPOPCNTDQ backend (x86_64 only). Never auto-selected; see `kernel_avx512.rs`.
    Avx512,
    /// No Rust kernel. `of_kind(Avx2)` returns `ScalarKernel`.
    Avx2,
}
