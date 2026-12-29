// brain/scheduler/api/signal_id.rs — the identifier minted when a signal is
// registered, and its generator.

use std::sync::atomic::{AtomicU64, Ordering};

// Global monotonic counter mixed into SignalID entropy so that
// rapid-succession generate() calls (within the same nanosecond)
// always produce distinct identifiers. The counter is combined with
// the nanosecond timestamp via wrapping addition before the SplitMix64
// diffusion, which keeps the 32-hex output format identical while
// guaranteeing per-process uniqueness regardless of clock resolution.
static SIGNAL_ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Identifier minted when a signal is registered. UUID rendering is a
/// 32-char lowercase hex string without hyphens — matches
/// `JobID.generate`'s shape in QueueKit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SignalID(pub String);

impl SignalID {
    /// Generate a fresh identifier as a 32-character lowercase hex string.
    /// The entropy mixes a monotonic atomic counter with `SystemTime`
    /// nanoseconds before SplitMix64 diffusion, guaranteeing uniqueness
    /// even when called multiple times within the same nanosecond.
    pub fn generate() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        // Combine the counter with the timestamp so rapid-succession calls
        // never collide even when the clock has not advanced.
        let counter = SIGNAL_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        let seed = nanos.wrapping_add(counter.wrapping_mul(0x6C62272E07BB0142));
        let mut s = seed.wrapping_mul(0x9E3779B97F4A7C15);
        let mut buf = String::with_capacity(32);
        for _ in 0..4 {
            s ^= s >> 30;
            s = s.wrapping_mul(0xBF58476D1CE4E5B9);
            s ^= s >> 27;
            s = s.wrapping_mul(0x94D049BB133111EB);
            s ^= s >> 31;
            buf.push_str(&format!("{:016x}", s));
        }
        // 64 hex chars / 4 iters = 256 bits; trim to 32 chars (128 bits)
        // to match the ID shape documented on `SignalID`.
        buf.truncate(32);
        SignalID(buf)
    }
}
