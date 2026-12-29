//! An Arctic finder member's `member_manifest.json` as read, before `ArcticMemberManifest` checks it.
use super::{ArcticHead, ArcticMemberOutput};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct RawArcticMemberManifest {
    #[serde(deserialize_with = "fact_extraction_kit::integral_i64")]
    pub(super) schema_version: i64,
    pub(super) architecture: String,
    pub(super) heads: BTreeMap<String, ArcticHead>,
    #[serde(deserialize_with = "fact_extraction_kit::integral_usize")]
    pub(super) head_hidden_size: usize,
    pub(super) temperature: f64,
    #[serde(default)]
    pub(super) sequence_lengths: Option<serde_json::Value>,
    #[serde(default)]
    pub(super) output: Option<ArcticMemberOutput>,
}

impl RawArcticMemberManifest {
    pub(super) fn effective_sequence_lengths(&self) -> Result<Vec<usize>, &'static str> {
        let refusal = "invalid Arctic finder member";
        match self.schema_version {
            1 => return Ok(vec![512]),
            2 => {}
            _ => return Err(refusal),
        }
        let values = self.sequence_lengths.as_ref().and_then(serde_json::Value::as_array).ok_or(refusal)?;
        // as_u64 rejects float tokens, including integral floats such as 512.0.
        let lengths: Vec<usize> = values.iter().map(|value| {
            value.as_u64().and_then(|length| usize::try_from(length).ok()).ok_or(refusal)
        }).collect::<Result<_, _>>()?;
        if lengths.is_empty()
            || lengths.iter().any(|&length| length < 3)
            || !lengths.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Err(refusal);
        }
        Ok(lengths)
    }
}
