use super::*;

impl ContainerFingerprintStore {
    pub const WING_ROLLUP_ROOM: &'static str = "";

    pub fn new(storage: Arc<dyn Storage>) -> Result<Self, LocusKitError> {
        schema::open_current(storage.as_ref(), false)?;
        Ok(ContainerFingerprintStore { storage })
    }
}
