use super::{WorkerRequest, PROTOCOL_VERSION};

impl WorkerRequest {
    /// A request of this protocol with no operation, for a caller to select
    /// exactly one on (`..WorkerRequest::empty(id)`).
    pub fn empty(request_id: u64) -> Self {
        Self { protocol_version: PROTOCOL_VERSION, request_id, extraction: None, shaped_prompt: None, classifier_load: None,
            classify: None, generate: None, classifier_unload: None, encode: None, score: None, health: None }
    }

    /// The number of operations the request selects; a worker serves one.
    pub fn operation_count(&self) -> usize {
        [self.extraction.is_some(), self.shaped_prompt.is_some(), self.classifier_load.is_some(),
         self.classify.is_some(), self.generate.is_some(), self.classifier_unload.is_some(),
         self.encode.is_some(), self.score.is_some(), self.health.is_some()]
            .iter().filter(|selected| **selected).count()
    }

    /// Whether the request selects an operation only `mootai` serves.
    pub fn is_model_operation(&self) -> bool {
        self.encode.is_some() || self.score.is_some() || self.health.is_some()
    }

    /// Whether the request selects a classifier operation.
    pub fn is_classifier_operation(&self) -> bool {
        self.classifier_load.is_some() || self.classify.is_some() || self.generate.is_some()
            || self.classifier_unload.is_some()
    }
}
