// `SELECTION_PRIORITY`: the kinds `for_current_platform()` walks, in order.

use super::*;

/// Kinds in selection order, highest priority first. Rust has no Metal or
/// NEON kernel, so the list holds only kinds this port can run. AVX-512 is
/// explicit-only (SUBSTRATEKERNEL_SPEC § 5.3) and is not in the list.
/// `Simd` is the aarch64 choice under `simd-nightly`; see `is_admitted`.
pub(crate) const SELECTION_PRIORITY: [KernelKind; 2] = [KernelKind::Simd, KernelKind::Scalar];
