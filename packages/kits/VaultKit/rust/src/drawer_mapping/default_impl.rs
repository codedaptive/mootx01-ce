use super::{DrawerMapping, DEFAULT_ADDED_BY};
use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID;

impl Default for DrawerMapping {
    fn default() -> Self {
        Self::new(DEFAULT_ADDED_BY, IMPORT_EMBEDDING_MODEL_ID)
    }
}
