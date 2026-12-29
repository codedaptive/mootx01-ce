use super::*;

impl ContainerFingerprintStore {
    pub(super) fn put(
        &self,
        wing: &str,
        room: &str,
        fp: ContainerFingerprint,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.storage
            .row_store()
            .upsert(TABLE, row_values(wing, room, fp, now), &["wing".to_string(), "room".to_string()])
            .map(|_| ())
            .map_err(LocusKitError::Storage)
    }
}
