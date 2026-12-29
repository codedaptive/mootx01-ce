// kernel.rs
//
// Portable kernel layer per cookbook § 4.4.
//
// Trait + scalar reference impl. The portable-SIMD fast path lives in
// `kernel_simd.rs`. The AVX-512 VPOPCNTQ backend lives in
// `kernel_avx512.rs` (x86_64 only; explicit `of_kind(KernelKind::Avx512)`
// requires avx512f + avx512vpopcntdq; never selected by `for_current_platform()`).
// No NEON or AVX2 kernel exists; those kinds fall through to ScalarKernel.
// All kernels MUST produce bit-identical output for the same inputs.

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hyperplane::HyperplaneFamily;
use substrate_types::count_vector::CountVector256;
use substrate_types::float_simhash_planes::FloatSimHashPlanes;
// report! uses $crate::Intellectus internally (the macro expands to
// intellectus_lib::Intellectus::is_enabled() / ::report_sample()),
// so only StatSample and the macro itself are directly referenced (in kernel/portable_kernel_impl.rs).
use intellectus_lib::{StatSample, report};

mod substrate_kernel_trait;
mod scalar_kernel;
mod scalar_kernel_impl;
mod substrate_kernel_for_scalar_kernel;
mod default_for_scalar_kernel;
mod kernel_kind;
mod kernel_kind_impl;
mod selection_priority;
mod select_kind;
mod is_available;
mod is_admitted;
mod portable_kernel;
mod portable_kernel_impl;

pub use substrate_kernel_trait::SubstrateKernel;
pub use scalar_kernel::ScalarKernel;
pub use kernel_kind::KernelKind;
pub(crate) use selection_priority::SELECTION_PRIORITY;
pub(crate) use select_kind::select_kind;
pub(crate) use is_available::is_available;
pub(crate) use is_admitted::is_admitted;
pub use portable_kernel::PortableKernel;

#[cfg(test)]
mod tests;
