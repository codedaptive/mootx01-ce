// `SimdKernel`: the portable-SIMD kernel struct.

/// SIMD-backed kernel using `std::simd::u64x4` lanes. Selected by
/// `for_current_platform()` on aarch64 when `simd-nightly` is enabled
/// (kernel/portable_kernel_impl.rs). `of_kind(KernelKind::Simd)` returns it on any
/// architecture that has the feature. Ops without an override inherit
/// the trait defaults.
pub struct SimdKernel;
