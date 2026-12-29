use substrate_kernel::kernel::KernelKind;

pub(crate) struct Args {
    pub(crate) seed: u64,
    pub(crate) kernel: Option<KernelKind>,
    pub(crate) n_list: Vec<usize>,
    pub(crate) k_list: Vec<usize>,
    pub(crate) out: Option<String>,
    pub(crate) quick: bool,
    pub(crate) metric: String,
}
