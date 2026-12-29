use super::MatrixRecordStore;
use crate::hydration::open_component;
use crate::matrix::record_store::MatrixRecordError;

impl MatrixRecordStore {
    /// Open the matrix tables on an open estate. An estate that records the
    /// current composite must already hold them, else this returns
    /// `StorageError::FrozenSchemaRequiresMigration`; any other store gets them
    /// when they are absent.
    pub(crate) fn attach(&self) -> Result<(), MatrixRecordError> {
        Ok(open_component(self.storage.as_ref(), &Self::schema_declaration())?)
    }
}
