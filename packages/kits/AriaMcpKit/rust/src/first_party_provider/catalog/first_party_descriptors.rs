use std::collections::BTreeSet;

use crate::v2::operation::{V2Availability, V2OperationDescriptor};

use super::FirstPartyCatalog;

pub(super) fn first_party_descriptors(catalog: &FirstPartyCatalog) -> Vec<V2OperationDescriptor> {
    catalog
        .operations
        .iter()
        .map(|operation| {
            operation.descriptor(V2Availability {
                required_lanes: BTreeSet::from(["first_party".to_owned()]),
                ..V2Availability::default()
            })
        })
        .collect()
}
