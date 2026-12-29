// `is_admitted`: the per-target admission predicate for selection.

use super::*;

/// Whether selection may choose `kind` on this target, per the measured
/// decisions in DECISION_HAMMING_BACKENDS_2026-05-17 and
/// DECISION_PHASE_2_FINAL_SELECTION_2026-05-18. `Simd` is admitted on aarch64
/// only: those measurements were taken on apple-m5-max, and no x86_64
/// measurement supports admitting it there. `Scalar` is always admitted.
/// Every other kind is refused. The NEON decision (about 193x slower than
/// SIMD) was measured on the Swift port, and Rust has no NEON kernel to admit.
pub(crate) fn is_admitted(kind: KernelKind) -> bool {
    match kind {
        KernelKind::Simd => cfg!(target_arch = "aarch64"),
        KernelKind::Scalar => true,
        KernelKind::Neon | KernelKind::Avx2 | KernelKind::Avx512 => false,
    }
}
