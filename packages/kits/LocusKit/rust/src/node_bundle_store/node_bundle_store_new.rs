use crate::error::LocusKitError;
use crate::schema;
use persistence_kit::storage::Storage;
use std::sync::Arc;

use super::NodeBundleStore;

impl NodeBundleStore {
    pub const WING_ROLLUP_ROOM: &'static str = "";

    pub fn new(storage: Arc<dyn Storage>) -> Result<Self, LocusKitError> {
        schema::open_current(storage.as_ref(), false)?;
        Ok(NodeBundleStore { storage })
    }
}
