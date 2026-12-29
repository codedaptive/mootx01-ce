use crate::provider_description::ProviderDescription;
use crate::{OnnxRuntimeError, ProviderEntry, ProviderList};

pub(crate) fn resolved_lists(
    described: Vec<ProviderDescription>,
    resolve: impl Fn(&ProviderDescription) -> Result<Option<ProviderEntry>, OnnxRuntimeError>,
) -> Result<Vec<ProviderList>, OnnxRuntimeError> {
    described
        .iter()
        .filter_map(|description| {
            resolve(description).map(|entry| entry.map(|entry| ProviderList { name: description.name(), entry })).transpose()
        })
        .collect()
}

#[cfg(test)]
#[path = "resolved_lists_tests.rs"]
mod tests;
