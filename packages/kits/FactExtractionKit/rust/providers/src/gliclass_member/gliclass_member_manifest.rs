//! `GliclassMemberManifest`: a GLiClass finder member's manifest and its checks.
use crate::gliclass_runtime::{ClassTokenPooling, GliclassRuntimeShape};
use serde::Deserialize;
use std::path::Path;
use super::{GLICLASS_MEMBER_ARCHITECTURE, MEMBER_MANIFEST};

#[derive(Clone, Debug, Deserialize)]
pub struct GliclassMemberManifest {
    #[serde(deserialize_with = "fact_extraction_kit::integral_i64")]
    pub schema_version: i64,
    pub architecture: String,
    pub runtime: String,
    pub labels: Vec<String>,
    #[serde(deserialize_with = "fact_extraction_kit::integral_usize")]
    pub max_labels: usize,
    #[serde(deserialize_with = "fact_extraction_kit::integral_usize")]
    pub sequence_length: usize,
    pub temperature: f64,
    pub class_token_pooling: ClassTokenPooling,
    #[serde(default)]
    pub text_features: bool,
}

impl GliclassMemberManifest {
    pub fn load(directory: &Path, runtime: &str) -> Result<Self, String> {
        let refusal = || "invalid GLiClass finder member".to_string();
        let manifest: Self = std::fs::read(directory.join(MEMBER_MANIFEST))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .ok_or_else(refusal)?;
        if manifest.schema_version != 2
            || manifest.architecture != GLICLASS_MEMBER_ARCHITECTURE
            || manifest.runtime != runtime
            || manifest.labels.is_empty()
            || !manifest.labels.windows(2).all(|pair| pair[0] < pair[1])
            || manifest.max_labels != manifest.labels.len()
            || manifest.sequence_length == 0
            || !(manifest.temperature.is_finite() && manifest.temperature > 0.0)
        {
            return Err(refusal());
        }
        Ok(manifest)
    }

    /// The runtime shape this member states.
    pub fn shape(&self) -> GliclassRuntimeShape {
        GliclassRuntimeShape {
            label_capacity: self.max_labels,
            sequence_length: self.sequence_length,
            temperature: self.temperature,
            class_token_pooling: self.class_token_pooling,
        }
    }
}
