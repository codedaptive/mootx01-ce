use substrate_kernel::kernel::KernelKind;

pub(crate) struct TopKMeasurement {
    pub(crate) kernel: KernelKind,
    pub(crate) n: usize,
    pub(crate) k: usize,
    pub(crate) iterations: u64,
    pub(crate) ns_min: u64,
    pub(crate) ns_mean: u64,
    pub(crate) ns_stddev: u64,
}
