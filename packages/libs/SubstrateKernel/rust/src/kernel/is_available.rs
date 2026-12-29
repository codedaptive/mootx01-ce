// `is_available`: the per-build availability predicate for selection.

use super::*;

/// Availability predicate offered to selection, fixed for a given build.
/// `Simd` requires `simd-nightly`; `Scalar` is always offered. `Avx512` is
/// false because it is explicit-only, not because it cannot be constructed.
/// Rust has no NEON or AVX2 kernel, so those kinds are false too.
pub(crate) fn is_available(kind: KernelKind) -> bool {
    match kind {
        KernelKind::Simd => cfg!(feature = "simd-nightly"),
        KernelKind::Scalar => true,
        KernelKind::Neon | KernelKind::Avx2 | KernelKind::Avx512 => false,
    }
}
