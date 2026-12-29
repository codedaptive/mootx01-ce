// Inherent impl of `Avx512HammingKernel`: the constructor and the CPUID check.

use super::*;

impl Avx512HammingKernel {
    /// Construct a new `Avx512HammingKernel`. The struct has no fields;
    /// this exists purely for API symmetry with other kernel types.
    pub fn new() -> Self { Self }

    /// Runtime feature check. Returns `true` when the executing CPU
    /// supports both AVX-512F (foundation 512-bit registers and
    /// instructions) and AVX-512VPOPCNTDQ (`VPOPCNTQ` and `VPOPCNTD`
    /// popcount instructions).
    ///
    /// `is_x86_feature_detected!` caches the CPUID result on first call
    /// (process-wide), so repeated calls are near-free (one atomic load
    /// after warm-up).
    ///
    /// This guard is called before every dispatch to the `unsafe` AVX-512
    /// inner functions, from `hamming_distance_256` and `hamming_distance_batch`.
    #[inline(always)]
    pub fn has_avx512_vpopcntdq() -> bool {
        is_x86_feature_detected!("avx512f")
            && is_x86_feature_detected!("avx512vpopcntdq")
    }
}
