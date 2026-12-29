// CROSS_ENCODER_IDLE_UNLOAD_MILLIS: idle time before a loaded cross encoder is released.

/// How long a loaded cross encoder may sit without a rerank before it is
/// released, in milliseconds (15 minutes). The model is hundreds of
/// megabytes of resident weights; a session that pauses longer than a coffee
/// break gives the memory back and pays one load on its next rerank.
pub const CROSS_ENCODER_IDLE_UNLOAD_MILLIS: i64 = 15 * 60 * 1000;
