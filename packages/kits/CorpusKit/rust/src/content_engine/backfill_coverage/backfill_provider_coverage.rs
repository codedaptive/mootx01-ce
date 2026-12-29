use super::*;

impl CorpusContentEngine {
    pub fn backfill_provider_coverage(
        &self,
        now_millis: i64,
        batch_size: usize,
    ) -> CorpusKitResult<usize> {
        let targets: Vec<(usize, String, String)> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                let digest = slot.basis_digest.lock().unwrap().clone();
                if digest.is_empty() {
                    return None;
                }
                Some((index, slot.model_id.clone(), digest))
            })
            .collect();
        if targets.is_empty() {
            return Ok(0);
        }
        if !matches!(
            self.configuration.index_unit(),
            CorpusIndexUnitPolicy::WholeContent
        ) {
            return Err(CorpusKitError::InvalidConfiguration(
                "backfill_provider_coverage supports the wholeContent index unit                  (the mandatory attached policy); passage engines reindex instead"
                    .into(),
            ));
        }
        self.backfill_coverage(now_millis, batch_size, targets)
    }
}
