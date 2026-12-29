// signal_read/signal_capabilities.rs — EstateCoordinator::signal_capabilities, the stored
// signals an estate can serve.

use super::{signal_underlying, SignalCapability, SignalKind, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// Capability discovery inspects held publication metadata; it never embeds
    /// a query or loads a provider. Per-query row/vocabulary availability can differ.
    pub fn signal_capabilities(&self, handle: &EstateHandle) -> Result<Vec<SignalCapability>, SignalReadError> {
        self.estate_for_verb(handle)
            .map_err(signal_underlying)?;
        use synapsekit::RIRepresentation;
        let generations = self.corpus_for(handle).map(|corpus| corpus.provider_generations()).unwrap_or_default();
        let mut capabilities: Vec<_> = [RIRepresentation::Fp32_2048, RIRepresentation::Int8_2048, RIRepresentation::Int8_512]
            .into_iter().filter(|profile| *profile == RIRepresentation::Fp32_2048
                || generations.iter().any(|(model, _)| model == profile.model_id()))
            .map(|profile| {
                let available = generations.iter().any(|(model, digest)| model == profile.model_id() && !digest.is_empty());
                SignalCapability {
                    kind: SignalKind::Dense,
                    model: if profile == RIRepresentation::Fp32_2048 { "ri" } else { profile.model_id() }.into(),
                    resolved_model_id: profile.model_id().into(),
                    supported_scopes: vec!["estate".into()], result_kind: "sources".into(),
                    availability: if available { "available" } else { "missing" }.into(),
                    reason: if available { None } else { Some("no_published_provider".into()) },
                }
            }).collect();
        if let Some(corpus) = self.corpus_for(handle) {
            let (storage, _, _) = corpus.scoped_lsa_resources();
            let rows = storage.row_store().query("vector_generations", None, &[], None, None)
                .map_err(signal_underlying)?;
            let mut models: Vec<_> = rows.iter().filter_map(|row| {
                match (row.get("model_id"), row.get("serving_generation")) {
                    (Some(persistence_kit::TypedValue::Text(model)), Some(persistence_kit::TypedValue::Int(epoch)))
                        if model.starts_with("lsa-v1/") && *epoch > 0 => Some(model.clone()),
                    _ => None,
                }
            }).collect();
            models.sort();
            capabilities.extend(models.into_iter().map(|model| SignalCapability {
                kind: SignalKind::Dense, model: "lsa".into(), resolved_model_id: model,
                supported_scopes: vec!["wing".into(), "estate".into()], result_kind: "sources".into(),
                availability: "available".into(), reason: None,
            }));
        }
        if let Some(encoder) = self.registered_span_encoder(handle) {
            for (kind, result_kind) in [(SignalKind::Dense, "sources"), (SignalKind::Centroid, "containers")] {
                let supported_scopes = if kind == SignalKind::Centroid {
                    vec!["estate".into(), "wing".into(), "room".into()]
                } else { vec!["estate".into()] };
                capabilities.push(SignalCapability { kind, model: "arctic".into(),
                    resolved_model_id: encoder.spec().model_id.clone(), supported_scopes,
                    result_kind: result_kind.into(), availability: "available".into(), reason: None });
            }
        }
        Ok(capabilities)
    }
}
