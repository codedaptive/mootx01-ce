use std::collections::BTreeSet;

use serde::Deserialize;

use crate::v2::operation::{V2Availability, V2OperationDescriptor};

use super::CatalogOperation;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct McpCatalog {
    operations: Vec<CatalogOperation>,
}

pub(super) fn mcp_descriptors_from(json: &str) -> serde_json::Result<Vec<V2OperationDescriptor>> {
    let catalog: McpCatalog = serde_json::from_str(json)?;
    Ok(catalog
        .operations
        .iter()
        .map(|operation| {
            let required_features: BTreeSet<String> = match operation.requires.as_slice() {
                [] => BTreeSet::from(["core".to_owned()]),
                requires => requires.iter().cloned().collect(),
            };
            operation.descriptor(V2Availability { required_features, ..V2Availability::default() })
        })
        .collect())
}
