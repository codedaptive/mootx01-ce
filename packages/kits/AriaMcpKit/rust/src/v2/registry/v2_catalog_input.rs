use crate::v2::operation::{V2DirectoryRecord, V2OperationDescriptor};

/// Source data for construction before availability filtering.
#[derive(Debug, Clone, Default)]
pub struct V2CatalogInput {
    pub operations: Vec<V2OperationDescriptor>,
    pub directory_records: Vec<V2DirectoryRecord>,
}
