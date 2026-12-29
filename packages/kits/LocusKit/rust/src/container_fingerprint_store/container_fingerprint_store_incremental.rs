use super::*;

impl ContainerFingerprintStore {
    /// OR one drawer's bitmaps into its room-level and wing-level rows,
    /// and AND the operational bitmap into the `operationalAND` column.
    ///
    /// Called on every capture (new drawer, bit 19 clear). Bit 19 has no writer
    /// at schema v19, but a row written before v19 may still carry it set, so
    /// the AND only ever lowers bit 19 here:
    /// - Capture (bit 19 = 0): ANDs 0 into operationalAND → lowers bit 19
    ///   (safe; room will not be skipped by the sweep).
    /// - Bit 19 = 1 (a row from before v19): ANDs 1 → no change to bit 19 in AND
    ///   (only a rebuild raises it).
    pub fn or_in(
        &self,
        wing: &str,
        room: &str,
        adjective: i64,
        operational: i64,
        provenance: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // The delta's AND is the drawer's operational value, so the fold ANDs it in.
        // A capture (bit 19 clear) lowers the AND. A set bit 19 leaves that bit
        // unchanged; only a rebuild raises a bit.
        let delta = ContainerFingerprint::new_with_and(adjective, operational, provenance, operational);
        self.or_into(wing, room, delta, now)?;
        self.or_into(wing, Self::WING_ROLLUP_ROOM, delta, now)
    }

    fn or_into(
        &self,
        wing: &str,
        room: &str,
        delta: ContainerFingerprint,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.update_row(wing, room, now, |current| {
            Some(current.unwrap_or(ContainerFingerprint::ZERO).merging(delta))
        })
    }

    /// AND an operational bitmap into the `operationalAND` column for the
    /// room and wing rows, leaving the three OR columns unchanged.
    ///
    /// Use this after a bit-CLEAR event on a LIVE (non-tombstoned) drawer
    /// to prevent the distillation sweep from falsely skipping the container.
    /// Lowering the AND is always safe (under-approximation → safe direction).
    ///
    /// Tombstone/expunge paths do NOT need to call this — the sweep only
    /// visits active drawers, so a tombstoned drawer's cleared bit 19 never
    /// causes the sweep to miss work.
    pub fn and_in_operational(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.and_into_operational(wing, room, operational, now)?;
        self.and_into_operational(wing, Self::WING_ROLLUP_ROOM, operational, now)
    }

    fn and_into_operational(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.update_row(wing, room, now, |current| {
            // No row: nothing to lower.
            current.map(|mut fp| {
                fp.operational_and &= operational;
                fp
            })
        })
    }
}
