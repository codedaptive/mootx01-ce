// configuration_fingerprint.rs: `CorpusContentEngine` `covered_count`, `provider_generations` and the configuration fingerprints.

use super::*;

impl CorpusContentEngine {
    /// Coverage count for one held slot's model under its CURRENT basis
    /// digest — the verification-gate read.
    pub fn covered_count(&self, model_id: &str) -> CorpusKitResult<Option<usize>> {
        let Some(slot) = self.slots.iter().find(|s| s.model_id == model_id) else {
            return Ok(None);
        };
        let digest = slot.basis_digest.lock().unwrap().clone();
        Ok(Some(self.coverage_store.covered_count(model_id, &digest)?))
    }

    /// Every held slot's (model_id, basis_digest) in slot order.
    pub fn provider_generations(&self) -> Vec<(String, String)> {
        self.slots
            .iter()
            .map(|slot| {
                (
                    slot.model_id.clone(),
                    slot.basis_digest.lock().unwrap().clone(),
                )
            })
            .collect()
    }

    /// The configuration fingerprint for a WIRING (mode + model configs)
    /// WITHOUT constructing an engine — the gate/upgrade comparison input.
    /// MUST byte-match `configuration_fingerprint()` for the same wiring, and the
    /// Swift port's static `configurationFingerprint(mode:models:)`: the two ports
    /// compare fingerprints.
    pub fn configuration_fingerprint_for(
        mode: CorpusOperatingMode,
        models: &[EmbeddingModelConfig],
    ) -> String {
        let parts: Vec<String> = models
            .iter()
            .map(|config| {
                let (model_id, model_version, trainable): (String, String, bool) = match config {
                    EmbeddingModelConfig::Deterministic => {
                        let p = crate::corpus::make_deterministic_provider();
                        let pref = &p as &dyn synapsekit::EmbeddingProvider;
                        (
                            pref.model_id().to_string(),
                            pref.model_version().to_string(),
                            false,
                        )
                    }
                    EmbeddingModelConfig::RandomIndexing { provider } => (
                        provider.model_id().to_string(),
                        provider.model_version().to_string(),
                        true,
                    ),
                    EmbeddingModelConfig::Lsa { provider } => (
                        provider.model_id().to_string(),
                        provider.model_version().to_string(),
                        true,
                    ),
                    EmbeddingModelConfig::Pretrained { provider } => (
                        provider.model_id().to_string(),
                        provider.model_version().to_string(),
                        false,
                    ),
                };
                format!(
                    "{model_id}@{model_version}{}",
                    if trainable { ":T" } else { "" }
                )
            })
            .collect();
        format!(
            "iv{}|{}|{}",
            CONTENT_ENGINE_INDEX_VERSION,
            if mode == CorpusOperatingMode::Attached {
                "attached"
            } else {
                "standalone"
            },
            parts.join("|")
        )
    }

    /// This engine's configuration fingerprint: mode, index version, and
    /// every slot's identity+trainability in slot order. Excludes basis
    /// digests (retraining the same configuration is not a configuration
    /// change). MUST byte-match the Swift port for the same wiring.
    pub fn configuration_fingerprint(&self) -> String {
        let parts: Vec<String> = self
            .slots
            .iter()
            .map(|slot| {
                let handle = slot.handle.lock().unwrap();
                let p = handle.provider();
                format!(
                    "{}@{}{}",
                    p.model_id(),
                    p.model_version(),
                    if slot.fresh_basis_blob.is_some() {
                        ":T"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        format!(
            "iv{}|{}|{}",
            CONTENT_ENGINE_INDEX_VERSION,
            if self.configuration.mode() == CorpusOperatingMode::Attached {
                "attached"
            } else {
                "standalone"
            },
            parts.join("|")
        )
    }
}
