// source_revision.rs: a source's content and semantic context identity.

use serde::{Deserialize, Serialize};

use crate::derivations::DerivationStoreError;

use super::DerivationIdentity;

/// Content and semantic context identity; lifecycle and visibility are separate.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRevision {
    pub estate_id: String,
    pub source_id: String,
    pub content_digest: String,
    pub context_revision: String,
}

impl SourceRevision {
    pub fn new(estate_id: impl Into<String>, source_id: impl Into<String>,
        content_digest: impl Into<String>, context_revision: impl Into<String>) -> Self {
        Self { estate_id: estate_id.into(), source_id: source_id.into(),
            content_digest: content_digest.into(), context_revision: context_revision.into() }
    }

    pub fn canonical_data(&self) -> Result<Vec<u8>, DerivationStoreError> { DerivationIdentity::canonical_data(self) }
    pub fn digest(&self) -> Result<String, DerivationStoreError> {
        Ok(DerivationIdentity::digest("moot.source-revision.v1", &self.canonical_data()?))
    }
}
