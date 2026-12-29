use serde::{Deserialize, Serialize};
use super::{ClassifierLoad, ClassifierRequest, ClassifierUnload, EncodeRequest, GenerateRequest, HealthRequest,
    MootAIPayload, ScoreRequest};

/// One request envelope; a request selects exactly one operation. Swift twin:
/// `MootAIProtocol.Request`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerRequest {
    pub protocol_version: u32,
    pub request_id: u64,
    /// The Tiny worker's extraction request, a payload its kit owns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extraction: Option<MootAIPayload>,
    /// The Tiny worker's shaped prompt, a payload its kit owns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shaped_prompt: Option<MootAIPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classifier_load: Option<ClassifierLoad>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classify: Option<ClassifierRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generate: Option<GenerateRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classifier_unload: Option<ClassifierUnload>,
    /// `mootai` only: a batch of texts through a span encoder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encode: Option<EncodeRequest>,
    /// `mootai` only: passages scored against a query by a pair scorer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<ScoreRequest>,
    /// `mootai` only: no work, answered with the slots and load states.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<HealthRequest>,
}
