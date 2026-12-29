use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Fingerprints of every non-tombstoned drawer captured in the closed
    /// epoch-milliseconds window `[start_epoch, end_epoch]`, in
    /// HLC-ascending order within the window. Estate-level pass-through over
    /// `DrawerStore::fingerprints_captured_in`. Used by GLK to expose the
    /// per-window fingerprint read the Moment lens needs without NeuronKit
    /// (or aria-mcp) reaching the store directly (B-1 compliance).
    pub fn fingerprints_captured_in(
        &self,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<substrate_types::fingerprint256::Fingerprint256>, LocusKitError> {
        self.store.fingerprints_captured_in(start_epoch, end_epoch)
    }

    /// Every room-level container fingerprint (room non-empty) with its
    /// bitwise-OR aggregate. Estate-level pass-through over
    /// `DrawerStore::room_level_fingerprints`. The maintenance daemon's
    /// fingerprint-drift signal reads these through GLK as the live
    /// per-scope fingerprint; NeuronKit never touches the store.
    pub fn room_level_fingerprints(
        &self,
    ) -> Result<Vec<crate::container_fingerprint_store::RoomLevelEntry>, LocusKitError> {
        match &self.frozen_fingerprints {
            Some(store) => store.room_level_entries(),
            None => self.store.room_level_fingerprints(),
        }
    }

    pub(super) fn pruning_container_fingerprint(&self, wing: &str, room: &str) -> Result<Option<crate::container_fingerprint_store::ContainerFingerprint>, LocusKitError> {
        match &self.frozen_fingerprints {
            Some(store) => store.get(wing, room),
            None => self.store.get_container_fingerprint(wing, room),
        }
    }

    /// Time-bucketed fingerprint bit-activity series for `bit` over the most
    /// recent `bucket_count` buckets of width `bucket_seconds` (a SECONDS width;
    /// the store scales it to ms internally), ending at `ending_at` (epoch
    /// milliseconds; the clock is passed in, never read from the system).
    ///
    /// Estate-level pass-through over `DrawerStore::fingerprint_bit_series`.
    /// Used by GLK to expose the bit-series surface the Rhythm lens needs
    /// without NeuronKit (or CognitionKit) reaching the store directly (B-1 compliance).
    ///
    /// Returns `Err(LocusKitError::InvalidContent)` when `bit > 255`
    /// or `bucket_seconds < 1`. Returns an empty `Vec` when `bucket_count == 0`.
    pub fn fingerprint_bit_series(
        &self,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, LocusKitError> {
        self.store.fingerprint_bit_series(bit, bucket_seconds, bucket_count, ending_at)
    }
}
