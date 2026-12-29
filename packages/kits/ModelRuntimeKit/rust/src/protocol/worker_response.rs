use serde::{Deserialize, Serialize};
use crate::{ChipSlotCount, ModelLoadStatus, ModelPlacement};
use super::{ClassifierOutput, EncodeOutput, GenerationOutput, MootAIPayload, ScoreOutput};

/// One answer envelope. Swift twin: `MootAIProtocol.Response`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerResponse {
    pub protocol_version: u32,
    pub request_id: u64,
    // Absent fields are omitted, never written as null, so both ports encode
    // an answer to the same bytes (Swift's encoder omits a nil optional).
    /// The Tiny worker's extraction answer, a payload its kit owns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<MootAIPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_output: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// A `classify` answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classification: Option<ClassifierOutput>,
    /// A `generate` answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation: Option<GenerationOutput>,
    /// The package a `classifierLoad` or `classifierUnload` acted on.
    #[serde(default, rename = "acknowledgedPackageId", skip_serializing_if = "Option::is_none")]
    pub acknowledged_package_id: Option<String>,
    /// A classifier backend's `RuntimeFailure` by wire name, beside `error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_failure: Option<String>,
    /// The compute-ladder placements the child recorded since its last
    /// response (`ModelPlacements::take_unsent`), absent when none: how a
    /// load made in the child reaches the parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placements: Option<Vec<ModelPlacement>>,
    /// An `encode` answer (`mootai`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<EncodeOutput>,
    /// A `score` answer (`mootai`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoring: Option<ScoreOutput>,
    /// Free slots per chip after this answer; `mootai` sets it on every answer
    /// and the daemon sends exactly that many next requests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<ChipSlotCount>,
    /// The load state of every model `mootai` was asked to run; `mootai` sets
    /// it on every answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_state: Option<Vec<ModelLoadStatus>>,
}
