use super::*;

/// The aggregate store. Holds an `Arc<dyn Storage>` and reads / writes
/// rows in the `container_fingerprints` table.
pub struct ContainerFingerprintStore {
    pub(super) storage: Arc<dyn Storage>,
}
