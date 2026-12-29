// autonomic_governor/pool_reduce_file_cap.rs
//
// The `POOL_REDUCE_FILE_CAP` constant.

/// Maximum number of pool submissions the pool-reduce duty drains per tick.
///
/// The reduce runs synchronously on the governor tick, so it processes at most
/// this many of the OLDEST submissions per run; a larger backlog drains over
/// successive ticks (bounded near-realtime drain). The reduce is not deferred
/// when the pool exceeds the cap: that would skip the very reduce that shrinks
/// the pool and let it grow without bound.
pub const POOL_REDUCE_FILE_CAP: usize = 500;
