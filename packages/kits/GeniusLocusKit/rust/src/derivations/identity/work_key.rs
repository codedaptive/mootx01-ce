// work_key.rs: the identity of a piece of derivation work.

use serde::{Deserialize, Serialize};

use crate::derivations::DerivationStoreError;

use super::{DerivationIdentity, SourceRevision};

/// Qualified providers recognize identical work without including device/package.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkKey {
    pub source_revision: SourceRevision,
    pub task_id: String,
    pub semantic_recipe_id: String,
    pub catalog_id: String,
    pub target_policy_revision: String,
}

impl WorkKey {
    pub fn new(source_revision: SourceRevision, task_id: impl Into<String>,
        semantic_recipe_id: impl Into<String>, catalog_id: impl Into<String>,
        target_policy_revision: impl Into<String>) -> Self {
        Self { source_revision, task_id: task_id.into(), semantic_recipe_id: semantic_recipe_id.into(),
            catalog_id: catalog_id.into(), target_policy_revision: target_policy_revision.into() }
    }

    pub fn canonical_data(&self) -> Result<Vec<u8>, DerivationStoreError> { DerivationIdentity::canonical_data(self) }
    pub fn digest(&self) -> Result<String, DerivationStoreError> {
        Ok(DerivationIdentity::digest("moot.work-key.v1", &self.canonical_data()?))
    }
}
