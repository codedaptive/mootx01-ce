use super::*;

impl CorpusContentEngine {
    pub(crate) fn settle_owed(&self, at_millis: i64) -> CorpusKitResult<bool> {
        if self.settle_young_basis_if_grown(at_millis, true)? {
            return Ok(true);
        }
        Ok(self.young_grown_model_ids()?.is_empty())
    }
}
