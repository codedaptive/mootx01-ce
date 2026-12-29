use super::*;

/// GLK owns SourceRevision; this lower-layer association stores its digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactDerivationBinding {
    pub fact_id: String,
    pub result_id: String,
    pub source_revision_digest: String,
    pub work_key_digest: String,
}
