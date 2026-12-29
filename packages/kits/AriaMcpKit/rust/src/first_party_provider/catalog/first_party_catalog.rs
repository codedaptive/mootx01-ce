use serde::Deserialize;

use crate::v2::catalog::CatalogOperation;

use super::AdmittedTuple;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FirstPartyCatalog {
    pub(crate) provider_name: String,
    pub(crate) contract_version: String,
    pub(crate) aria_supported_version: String,
    pub(crate) capabilities: Vec<String>,
    pub(crate) admitted_older: Vec<AdmittedTuple>,
    pub(crate) operations: Vec<CatalogOperation>,
}
