// default_encoder_batch_size.rs: `DEFAULT_ENCODER_BATCH_SIZE`, the span encoder's default batch size.

/// Default `batch_size` when activation supplies none: the non-iOS
/// `encoder_batch` default (the Rust port never runs on iOS).
pub const DEFAULT_ENCODER_BATCH_SIZE: usize = 64;
