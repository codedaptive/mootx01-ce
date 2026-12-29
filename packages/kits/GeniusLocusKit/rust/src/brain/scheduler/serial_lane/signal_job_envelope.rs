// `SignalJobEnvelope`: the JSON wire payload of one standing-signal job on
// the signals stream, with its payload byte codec.

use serde::{Deserialize, Serialize};

mod from_emission;
mod to_emission;

/// Wire payload for a standing-signal job in the shared `queue.sqlite`,
/// `stream_id = "signals"`. Encodes one `SignalEmission` as JSON.
///
/// Field names are kept stable for training-data cleanliness. Each port's
/// `queue.sqlite` is its own, so byte-for-byte wire identity is not required.
///
/// Serialization: `to_payload()` → `serde_json::to_vec` → `Job.payload`;
/// `from_payload()` → `serde_json::from_slice` on drain.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct SignalJobEnvelope {
    /// The SignalID that produced this emission, as a string. Stored in the
    /// payload so the drain loop can attribute outcomes back to the signal record.
    signal_id: String,
    /// The emission class: "propose", "associate", "mutate_candidate", or
    /// "diagnostic". Matches `SignalEmission::class_tag()`.
    pub(super) class_tag: String,
    /// Present for `propose` and `mutate_candidate` emissions: target row ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    propose_target: Option<String>,
    /// Present for `propose` emissions: the ProposalKind raw value.
    #[serde(skip_serializing_if = "Option::is_none")]
    propose_kind: Option<String>,
    /// Present for `propose` emissions: optional human-readable justification.
    #[serde(skip_serializing_if = "Option::is_none")]
    propose_justification: Option<String>,
    /// Present for `associate` emissions: the first member row ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    associate_a: Option<String>,
    /// Present for `associate` emissions: the second member row ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    associate_b: Option<String>,
    /// Present for `associate` emissions: the link weight.
    #[serde(skip_serializing_if = "Option::is_none")]
    associate_weight: Option<f64>,
    /// Present for `mutate_candidate` emissions: the mutation kind tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    mutate_kind: Option<String>,
    /// Present for `diagnostic` emissions: the diagnostic title.
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostic_title: Option<String>,
    /// Present for `diagnostic` emissions: the diagnostic detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostic_detail: Option<String>,
    /// Present for `diagnostic` emissions: observed_at nanoseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostic_observed_at_nanos: Option<i64>,
}

impl SignalJobEnvelope {

    pub(super) fn to_payload(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("SignalJobEnvelope serialization cannot fail")
    }

    pub(super) fn from_payload(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}
