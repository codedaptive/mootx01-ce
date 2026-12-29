use crate::v2::operation::V2OperationDescriptor;

use super::DESCRIPTORS;

pub fn descriptors() -> Vec<V2OperationDescriptor> {
    DESCRIPTORS.clone()
}
