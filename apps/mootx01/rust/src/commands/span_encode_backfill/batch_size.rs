//! commands/span_encode_backfill/batch_size.rs — drawers per encode call.

/// Drawers per encode call: the default `encoder_batch` outside iOS (§7).
pub(crate) const BATCH_SIZE: usize = 64;
