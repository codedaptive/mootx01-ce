// Inherent impl of `PortableKernel`: platform selection, explicit selection
// and the top-K agreement check.

use super::*;

impl PortableKernel {
    /// Select the kernel for the current platform: `select_kind` over
    /// `SELECTION_PRIORITY` (Simd, then Scalar). The first kind that is both
    /// available and admitted wins, and Scalar is returned when none survives.
    ///
    /// Simd survives on aarch64 with the `simd-nightly` feature and returns
    /// `SimdKernel` there. Every other build returns `ScalarKernel`. Simd is
    /// admitted on aarch64 only (see `is_admitted`). Rust has no Metal or NEON
    /// kernel, and AVX-512 is never in the list (SUBSTRATEKERNEL_SPEC § 5.3):
    /// the selector path to it is `of_kind(KernelKind::Avx512)` (`Avx512HammingKernel::new()` is also public). See `kernel_avx512.rs`.
    ///
    /// Availability and admission are `cfg!` checks, so the result is fixed for
    /// a given build. Nothing is measured at run time.
    ///
    /// Telemetry: emits `substrate.kernel.backend_selected` via
    /// IntellectusLib when monitoring is enabled. When monitoring is
    /// OFF (the default), the `report!` macro body is never evaluated
    /// and no clock is called (single atomic load + branch only).
    /// No `substrate.kernel.fallback` metric is emitted.
    pub fn for_current_platform() -> Box<dyn SubstrateKernel> {
        let selected: Box<dyn SubstrateKernel> =
            Self::of_kind(select_kind(&SELECTION_PRIORITY, is_available, is_admitted));

        // Emit backend_selected telemetry. The ts (epoch seconds) is read
        // inside the report! block, so no clock is read unless monitoring
        // is enabled. The math engines never call a clock; this
        // factory-level side effect does. Monitoring is off by default.
        //
        // The arch tag is a compile-time string taken from the target_arch
        // value. Stable across the binary's lifetime.
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("backend".to_string(), selected.kind().as_str().to_string());
            tags.insert("arch".to_string(), PortableKernel::current_arch_tag().to_string());
            StatSample::metric(
                "substrate.kernel.backend_selected".to_string(),
                1.0,
                tags,
                ts,
            )
        });

        selected
    }

    /// Compile-time-constant architecture tag for telemetry. Carries the
    /// target_arch value that the kernel selection cfg also tests.
    /// "aarch64" on Apple Silicon and ARM64 Linux; "x86_64" on Intel/AMD;
    /// "other" on all remaining targets. Values use Rust's `target_arch` names
    /// (`aarch64`, not `arm64`).
    pub fn current_arch_tag() -> &'static str {
        #[cfg(target_arch = "aarch64")]
        { "aarch64" }
        #[cfg(target_arch = "x86_64")]
        { "x86_64" }
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        { "other" }
    }

    /// Explicit selector for the conformance harness.
    pub fn of_kind(kind: KernelKind) -> Box<dyn SubstrateKernel> {
        match kind {
            KernelKind::Scalar => Box::new(ScalarKernel::new()),
            KernelKind::Simd => {
                #[cfg(feature = "simd-nightly")]
                {
                    Box::new(crate::kernel_simd::SimdKernel::new())
                }
                #[cfg(not(feature = "simd-nightly"))]
                {
                    Box::new(ScalarKernel::new())
                }
            }
            // Avx512 — explicit Hamming-family selection:
            //
            // On x86_64, return `Avx512HammingKernel` only after CPUID confirms
            // avx512f + avx512vpopcntdq. Otherwise return `ScalarKernel`, so the
            // returned kind identifies whether the AVX-512 Hamming path is live.
            // Non-Hamming ops on Avx512HammingKernel remain scalar/default.
            //
            // The kernel's methods also check CPUID before unsafe intrinsics;
            // direct construction is safe even on unsupported x86_64 CPUs.
            // On other architectures `kernel_avx512` is not compiled, and this
            // arm returns `ScalarKernel`. `for_current_platform()` never selects
            // Avx512; only explicit construction (this selector, or `Avx512HammingKernel::new()`) offers it.
            KernelKind::Avx512 => {
                #[cfg(target_arch = "x86_64")]
                {
                    if crate::kernel_avx512::Avx512HammingKernel::has_avx512_vpopcntdq() {
                        Box::new(crate::kernel_avx512::Avx512HammingKernel::new())
                    } else {
                        Box::new(ScalarKernel::new())
                    }
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    // AVX-512 is x86_64-only; no equivalent on this platform.
                    Box::new(ScalarKernel::new())
                }
            }
            // NEON and AVX2 have no Rust kernel; both fall through to
            // scalar. Simd is the aarch64 selection under simd-nightly
            // (see for_current_platform).
            KernelKind::Neon | KernelKind::Avx2 => {
                Box::new(ScalarKernel::new())
            }
        }
    }

    /// Returns whether the two kernels' top-K agree: true when `lhs` and
    /// `rhs` return the same `hamming_top_k` result for this probe and
    /// candidate set. Only the top-K path is compared. This function does
    /// not assert; callers decide what a disagreement means.
    pub fn top_k_agrees(lhs: &dyn SubstrateKernel,
                        rhs: &dyn SubstrateKernel,
                        probe: &Fingerprint256,
                        candidates: &[Fingerprint256],
                        k: usize) -> bool {
        let l = lhs.hamming_top_k(probe, candidates, k);
        let r = rhs.hamming_top_k(probe, candidates, k);
        l == r
    }
}
