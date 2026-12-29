use super::{ManagedSelector, SelectorRuntime};
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding};
use model_runtime_kit::{now_millis, ClassificationRequest, RuntimeFailure, RuntimePriority, RuntimeReserveRequest};
use std::collections::BTreeMap;

impl ManagedSelector {
    pub(super) fn find_on(&self, runtime: &dyn SelectorRuntime, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        self.policy.check_source_window(text)?;
        let deadline = now_millis().saturating_add(60_000);
        let map = |error: RuntimeFailure| {
            let message = format!("Arctic selector: {error}");
            match error {
                RuntimeFailure::RequestLimitExceeded => FactExtractionError::NeedsSubdivision(message),
                RuntimeFailure::ResourceDenied
                | RuntimeFailure::UnavailableBackend
                | RuntimeFailure::UnsupportedPackage
                | RuntimeFailure::AssetMismatch => FactExtractionError::Unavailable(message),
                RuntimeFailure::DeadlineExceeded => FactExtractionError::TimedOut(message),
                RuntimeFailure::MalformedOutput => FactExtractionError::MalformedResponse(message),
                RuntimeFailure::ReservedMarker => FactExtractionError::InvalidRequest(message),
                RuntimeFailure::Cancelled | RuntimeFailure::InferenceFailed => {
                    FactExtractionError::InferenceFailed(message)
                }
            }
        };
        runtime.register(self.descriptor.clone()).map_err(map)?;
        let lease = runtime
            .reserve(RuntimeReserveRequest {
                owner_id: self.owner_id.clone(),
                package_id: self.descriptor.package_id.clone(),
                priority: RuntimePriority::Background,
                request_bytes: 0,
                deadline_millis: deadline,
            })
            .map_err(map)?;
        let result = (|| {
            let session = runtime
                .session(&self.descriptor.package_id, &lease)
                .map_err(map)?;
            let scores = runtime
                .classify(
                    &session,
                    &ClassificationRequest {
                        request_id: uuid::Uuid::new_v4(),
                        text: text.into(),
                        labels: self.labels.clone(),
                        multi_label: true,
                        task_recipe: "arctic-selected-tiny-v2".into(),
                        limit: self.labels.len(),
                        deadline_millis: deadline,
                    },
                )
                .map_err(map)?;
            let mut categories = BTreeMap::new();
            let mut variants: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
            for score in scores.scores {
                let (head, label): (String, String) = serde_json::from_str(&score.label_id)
                    .map_err(|e| FactExtractionError::MalformedResponse(e.to_string()))?;
                if head == "categories" {
                    categories.insert(label, score.value);
                } else if let Some(template) = head.strip_prefix("variant__") {
                    variants
                        .entry(template.into())
                        .or_default()
                        .insert(label, score.value);
                }
            }
            self.policy.findings(&categories, &variants)
        })();
        runtime.release(&lease);
        result
    }
}
