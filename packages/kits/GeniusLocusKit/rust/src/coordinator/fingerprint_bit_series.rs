//! `EstateCoordinator::fingerprint_bit_series`: Time-bucketed fingerprint bit-activity series for
//! `bit` over the most recent `bucket_count` buckets of width `bucket_seconds` (a SECONDS width;
//! the store scales it to ms internally), ending at `ending_at` (epoch milliseconds,
//! epoch-millisecond instants — deterministic clock, never read system time).

use super::*;

impl EstateCoordinator {
    // MARK: - fingerprint_bit_series

    /// Time-bucketed fingerprint bit-activity series for `bit` over the most
    /// recent `bucket_count` buckets of width `bucket_seconds` (a SECONDS width;
    /// the store scales it to ms internally), ending at `ending_at` (epoch
    /// milliseconds, epoch-millisecond instants — deterministic clock, never read system time).
    ///
    /// Top-level GLK surface for the Rhythm recipe. Delegates to
    /// `Estate::fingerprint_bit_series`, which passes through to
    /// `DrawerStore::fingerprint_bit_series`.
    /// (B-1 compliance — CognitionKit and NeuronKit call this, never the store directly).
    ///
    /// Returns `Err(VerbDispatchError)` for stale handles, `bit > 255`,
    /// or `bucket_seconds < 1`. Returns an empty `Vec` when `bucket_count == 0`.
    pub fn fingerprint_bit_series(
        &self,
        handle: &EstateHandle,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .fingerprint_bit_series(bit, bucket_seconds, bucket_count, ending_at)
            .map_err(|e| remap("glkFingerprintBitSeries", "", e).into())
    }
}
