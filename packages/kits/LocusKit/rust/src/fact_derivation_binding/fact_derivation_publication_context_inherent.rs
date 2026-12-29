use super::*;

impl FactDerivationPublicationContext {
    pub fn new(result_id: impl Into<String>, work_key_digest: impl Into<String>,
        source_revision_digest: impl Into<String>, expected_content_kind: i64) -> Self {
        Self { result_id: result_id.into(), work_key_digest: work_key_digest.into(),
            source_revision_digest: source_revision_digest.into(), expected_content_kind, source_complete: true,
            canonical_values: std::collections::BTreeMap::new() }
    }
}
