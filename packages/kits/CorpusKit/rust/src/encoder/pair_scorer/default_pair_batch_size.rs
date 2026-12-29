// default_pair_batch_size.rs: `DEFAULT_PAIR_BATCH_SIZE`, the pair scorer's default batch size.

/// Default `batch_size` when the caller supplies none: the lab's
/// `batch_size` of 8, which held FP32 latency flat on CPU.
pub const DEFAULT_PAIR_BATCH_SIZE: usize = 8;
