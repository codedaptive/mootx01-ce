use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AdmittedTuple {
    pub(crate) contract_version: String,
    pub(crate) capability_digest: String,
}
