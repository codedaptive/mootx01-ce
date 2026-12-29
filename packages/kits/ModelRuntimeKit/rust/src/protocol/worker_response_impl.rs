use crate::{ModelPlacements, RuntimeFailure};
use super::{runtime_failure_name, ClassifierOutput, GenerationOutput, WorkerResponse, PROTOCOL_VERSION};

impl WorkerResponse {
    /// An answer with no payload, for the constructors below (and `mootai`'s
    /// `health` and model answers) to fill.
    pub fn empty(request_id: u64) -> Self {
        Self { protocol_version: PROTOCOL_VERSION, request_id, result: None, error: None, raw_output: None,
            error_code: None, classification: None, generation: None, acknowledged_package_id: None,
            runtime_failure: None, placements: None, encoding: None, scoring: None, slots: None, load_state: None }
    }

    /// This response with the placements `record` holds unsent, taken from
    /// it; unchanged when it holds none. A worker child sends every response
    /// through this. Swift twin: `Response.carryingPlacements(from:)`.
    pub fn carrying_placements(mut self, record: &ModelPlacements) -> Self {
        let unsent = record.take_unsent();
        if !unsent.is_empty() { self.placements = Some(unsent); }
        self
    }

    /// A refusal with `error` as its text.
    pub fn failure(request_id: u64, error: impl Into<String>) -> Self {
        Self { error: Some(error.into()), ..Self::empty(request_id) }
    }

    /// A classifier backend's refusal: its wire name as both the error text
    /// and `runtimeFailure`, as Swift writes it.
    pub fn runtime_failure(request_id: u64, failure: &RuntimeFailure) -> Self {
        let name = runtime_failure_name(failure);
        Self { runtime_failure: Some(name.into()), ..Self::failure(request_id, name) }
    }

    /// The acknowledgement of a load or unload of `package_id`.
    pub fn acknowledgement(request_id: u64, package_id: impl Into<String>) -> Self {
        Self { acknowledged_package_id: Some(package_id.into()), ..Self::empty(request_id) }
    }

    /// A `classify` answer.
    pub fn classification(request_id: u64, output: ClassifierOutput) -> Self {
        Self { classification: Some(output), ..Self::empty(request_id) }
    }

    /// A `generate` answer.
    pub fn generation(request_id: u64, output: GenerationOutput) -> Self {
        Self { generation: Some(output), ..Self::empty(request_id) }
    }

    /// An answer carrying a model's raw output text.
    pub fn raw_success(request_id: u64, output: String) -> Self {
        Self { raw_output: Some(output), ..Self::empty(request_id) }
    }
}
