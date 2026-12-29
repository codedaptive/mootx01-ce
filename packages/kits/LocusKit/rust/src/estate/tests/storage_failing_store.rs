use super::support::FakeStore;
use crate::container_fingerprint_store::RoomLevelEntry;
use crate::drawer::Drawer;
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::estate_types::RowID;
use crate::manifest::ManifestValues;
use persistence_kit::StorageError;
use std::sync::Mutex;

pub(super) struct StorageFailingStore {
    inner: FakeStore,
    get_meta_error: Mutex<Option<StorageError>>,
    set_meta_error: Mutex<Option<StorageError>>,
}

impl StorageFailingStore {
    pub(super) fn new(inner: FakeStore) -> Self {
        Self {
            inner,
            get_meta_error: Mutex::new(None),
            set_meta_error: Mutex::new(None),
        }
    }

    pub(super) fn arm_get_meta(&self, error: StorageError) {
        *self.get_meta_error.lock().unwrap() = Some(error);
    }

    pub(super) fn arm_set_meta(&self, error: StorageError) {
        *self.set_meta_error.lock().unwrap() = Some(error);
    }
}

impl DrawerStore for StorageFailingStore {
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        self.inner.read_manifest()
    }

    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        match self.get_meta_error.lock().unwrap().as_ref() {
            Some(e) => Err(LocusKitError::Storage(e.clone())),
            None => self.inner.get_meta(key),
        }
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        match self.set_meta_error.lock().unwrap().as_ref() {
            Some(e) => Err(LocusKitError::Storage(e.clone())),
            None => self.inner.set_meta(key, value),
        }
    }

    fn drawer_ids(&self) -> Result<Vec<RowID>, LocusKitError> {
        self.inner.drawer_ids()
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.inner.all_drawers()
    }

    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        self.inner.room_level_fingerprints()
    }
}
