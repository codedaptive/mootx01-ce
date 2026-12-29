/// What a waiting reason carries before the quoted `--gpu-first` value and its
/// closing quote; `ModelHost::record_failure` builds the reason with it and
/// `ModelLoadStatus::gpu_first_value` reads the value back.
pub(super) const GPU_FIRST_HINT: &str = "restart mootai with --gpu-first \"";
