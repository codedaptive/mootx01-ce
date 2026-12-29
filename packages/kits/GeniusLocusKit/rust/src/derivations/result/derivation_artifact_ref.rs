// derivation_artifact_ref.rs: one artifact a derivation result references.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivationArtifactRef {
    pub artifact_id: String,
    pub kind: String,
    pub contract_version: i64,
    pub digest: String,
    pub byte_count: i64,
    pub part_count: i64,
}

impl DerivationArtifactRef {
    pub fn new(artifact_id: impl Into<String>, kind: impl Into<String>, contract_version: i64,
        digest: impl Into<String>, byte_count: i64, part_count: i64) -> Self {
        Self { artifact_id: artifact_id.into(), kind: kind.into(), contract_version,
            digest: digest.into(), byte_count, part_count }
    }
}
