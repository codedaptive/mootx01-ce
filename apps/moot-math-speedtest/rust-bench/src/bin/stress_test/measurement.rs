use substrate_kernel::kernel::KernelKind;

use super::mode::Mode;

pub(crate) struct Measurement {
    pub(crate) kernel: KernelKind,
    pub(crate) batch_size: usize,
    pub(crate) mode: Mode,
    pub(crate) iterations: u64,
    pub(crate) ns_min: u64,
    pub(crate) ns_mean: u64,
    pub(crate) ns_stddev: u64,
}
