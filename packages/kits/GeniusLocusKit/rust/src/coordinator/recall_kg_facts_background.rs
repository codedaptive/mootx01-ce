use super::*;

impl EstateCoordinator {
    /// `recall_kg_facts` without taking the foreground gate, for background callers (governor tick, signals, dreaming, duty workers).
    pub fn recall_kg_facts_background(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError> {
        #[cfg(feature = "test-seams")]
        self.record_foreground_busy_at_kg_fact_read();
        let estate = self.estate_for_verb(handle)?;
        estate.all_kg_facts().map_err(|e| remap("recallKGFacts", "", e).into())
    }
}
