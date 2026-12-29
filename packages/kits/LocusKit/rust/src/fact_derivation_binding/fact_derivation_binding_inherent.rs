use super::*;

impl FactDerivationBinding {
    pub fn new(fact_id: impl Into<String>, result_id: impl Into<String>, source_revision_digest: impl Into<String>, work_key_digest: impl Into<String>) -> Self {
        Self { fact_id: fact_id.into(), result_id: result_id.into(), source_revision_digest: source_revision_digest.into(), work_key_digest: work_key_digest.into() }
    }
}
