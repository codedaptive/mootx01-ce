use std::sync::LazyLock;

use crate::v2::capability_digest::CapabilityOperationDefinition;
use crate::v2::operation::V2OperationDescriptor;

use super::first_party_descriptors::first_party_descriptors;
use super::FirstPartyCatalog;

pub(in crate::first_party_provider) static CATALOG: LazyLock<FirstPartyCatalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../Catalog/generated/first_party.json"))
        .unwrap_or_else(|error| panic!("generated first_party catalog: {error}"))
});

pub(super) static DESCRIPTORS: LazyLock<Vec<V2OperationDescriptor>> =
    LazyLock::new(|| first_party_descriptors(&CATALOG));

pub(super) static DIGEST: LazyLock<String> = LazyLock::new(|| {
    let definitions: Vec<CapabilityOperationDefinition> =
        DESCRIPTORS.iter().map(CapabilityOperationDefinition::from).collect();
    crate::v2::capability_digest::capability_digest(&definitions)
});
