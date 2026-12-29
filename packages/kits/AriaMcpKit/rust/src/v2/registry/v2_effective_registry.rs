use std::collections::BTreeMap;

use crate::v2::operation::{V2AvailabilityInputs, V2DirectoryRecord, V2OperationDescriptor};

/// The only callable and directory records visible to the selected surface.
#[derive(Debug, Clone)]
pub struct V2EffectiveRegistry {
    pub(super) inputs: V2AvailabilityInputs,
    pub(super) operations: BTreeMap<String, V2OperationDescriptor>,
    pub(super) directory_records: BTreeMap<String, V2DirectoryRecord>,
}
