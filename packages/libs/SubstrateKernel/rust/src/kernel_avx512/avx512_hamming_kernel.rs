// `Avx512HammingKernel`: the AVX-512 VPOPCNTQ Hamming-NN kernel struct.

/// AVX-512 VPOPCNTQ-backed Hamming-NN kernel (x86_64 only).
///
/// Never selected by `PortableKernel::for_current_platform()`. The explicit
/// selector `PortableKernel::of_kind(KernelKind::Avx512)` returns this struct
/// only with `avx512f` + `avx512vpopcntdq`, and ScalarKernel otherwise.
/// See the module-level comment for why scalar stays the default.
///
/// Direct construction via `new()` is safe on every x86_64 host: without
/// `avx512f` + `avx512vpopcntdq`, its Hamming methods take the scalar XOR +
/// `count_ones` path. The result is bit-identical to the VPOPCNTQ path.
///
/// Non-Hamming operations (`simhash_block`, `or_reduce_256`,
/// `count_fold_256`) delegate to the scalar/default implementations.
/// This backend specialises exclusively on the Hamming-NN hot path.
pub struct Avx512HammingKernel;
