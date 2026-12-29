// derivation_result_part.rs: one part of a result artifact, carried as base64.

use serde::{Deserialize, Serialize};

use crate::derivations::DerivationIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivationResultPart {
    pub result_id: String,
    pub artifact_id: String,
    pub part_index: i64,
    pub digest: String,
    #[serde(with = "base64_bytes")]
    pub bytes: Vec<u8>,
}

impl DerivationResultPart {
    pub fn new(result_id: impl Into<String>, artifact_id: impl Into<String>, part_index: i64, bytes: Vec<u8>) -> Self {
        Self { result_id: result_id.into(), artifact_id: artifact_id.into(), part_index,
            digest: DerivationIdentity::raw_digest(&bytes), bytes }
    }
}

mod base64_bytes {
    use base64::Engine;
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&base64::engine::general_purpose::STANDARD.encode(bytes))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(deserializer)?;
        base64::engine::general_purpose::STANDARD.decode(text).map_err(serde::de::Error::custom)
    }
}
