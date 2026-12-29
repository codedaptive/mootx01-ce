//! One provider descriptor, looked up by public name.

use crate::v2::operation::V2OperationDescriptor;

use super::DESCRIPTORS;

pub(crate) fn descriptor(name: &str) -> Option<&'static V2OperationDescriptor> {
    DESCRIPTORS.iter().find(|descriptor| descriptor.public_name == name)
}
