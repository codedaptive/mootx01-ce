use std::sync::LazyLock;

use crate::v2::operation::V2OperationDescriptor;

use super::mcp_descriptors_from::mcp_descriptors_from;

static DESCRIPTORS: LazyLock<Vec<V2OperationDescriptor>> = LazyLock::new(|| {
    mcp_descriptors_from(include_str!("../../../../Catalog/generated/mcp.json"))
        .unwrap_or_else(|error| panic!("generated mcp catalog: {error}"))
});

pub(super) fn mcp_descriptors() -> &'static [V2OperationDescriptor] {
    &DESCRIPTORS
}
