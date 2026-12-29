// stored_signal_space.rs: `CorpusContentEngine::stored_signal_space`.

use super::SignalSpace;

impl crate::CorpusContentEngine {
    /// Describe only a complete, covered generation currently held by the engine.
    pub fn stored_signal_space(&self, model_id: &str) -> crate::CorpusKitResult<Option<SignalSpace>> {
        let Some(profile) = synapsekit::RIRepresentation::for_model_id(model_id) else { return Ok(None); };
        let Some((_, generation)) = self.provider_generations().into_iter().find(|(id, _)| id == model_id) else { return Ok(None); };
        if generation.is_empty() { return Ok(None); }
        let Some(covered) = self.covered_count(model_id)? else { return Ok(None); };
        let indexed = self.count()?;
        if indexed == 0 || covered != indexed || self.provider_generations().into_iter().find(|(id, _)| id == model_id).map(|(_, digest)| digest) != Some(generation.clone()) {
            return Ok(None);
        }
        Ok(Some(SignalSpace::new(model_id, generation,
            if profile == synapsekit::RIRepresentation::Fp32_2048 { "fp32" } else { "int8" },
            profile.dimensions() as i64, "corpus-effective-dense-text-v1")))
    }
}
