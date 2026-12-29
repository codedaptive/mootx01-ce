// float_simhash/dispatch_kernel.rs
//
// `dispatch_kernel`: The platform kernel, selected once and reused by `project` and `project_batch`.

use std::sync::OnceLock;

use substrate_kernel::kernel::{PortableKernel, SubstrateKernel};

/// The platform kernel, selected once and reused by `project` and
/// `project_batch`.
///
/// `PortableKernel::for_current_platform` returns `SimdKernel` only on aarch64
/// with the `simd-nightly` feature of SubstrateKernel. This crate does not enable
/// that feature itself, so on its own the kernel is `ScalarKernel` on every
/// target. Another crate in the same build can enable
/// `substrate-kernel/simd-nightly` (the speedtest bench does), because Cargo
/// unifies features across one build; on aarch64 the kernel is then
/// `SimdKernel` here as well.
///
/// The two entry points differ in which kernel op they reach. `project` calls
/// the single-vector op, which is the scalar reference. `project_batch` calls
/// the batch op, which is the trait default (a loop over the single op) on
/// `ScalarKernel`; only a `SimdKernel` built with `simd-nightly` overrides it.
pub(super) fn dispatch_kernel() -> &'static (dyn SubstrateKernel + 'static) {
    static KERNEL: OnceLock<Box<dyn SubstrateKernel>> = OnceLock::new();
    KERNEL
        .get_or_init(PortableKernel::for_current_platform)
        .as_ref()
}
