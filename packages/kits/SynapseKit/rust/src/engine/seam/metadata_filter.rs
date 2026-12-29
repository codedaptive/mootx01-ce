//! `MetadataFilter`: the search-time filter over record keys.

use super::*;

/// Filter applied during search to restrict results to a subset of
/// the indexed vectors. `None` fields are unconstrained.
#[derive(Debug, Clone, Default)]
pub struct MetadataFilter {
    /// If `Some`, only include vectors whose `model_id` matches.
    pub model_id: Option<String>,
    /// If `Some`, only include vectors whose `model_version` matches.
    pub model_version: Option<String>,
}

impl MetadataFilter {
    /// Returns `true` if `key` satisfies all constraints in the filter.
    pub fn accepts(&self, key: &VectorRecordKey) -> bool {
        if let Some(ref mid) = self.model_id {
            if &key.model_id != mid {
                return false;
            }
        }
        if let Some(ref ver) = self.model_version {
            if &key.model_version != ver {
                return false;
            }
        }
        true
    }
}
