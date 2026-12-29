// signal_read/signal_read_receipt.rs — SignalReadReceipt, what a signal read applied and
// found.

use super::{SignalReadCoverage, SignalScope, SignalSelector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalReadReceipt {
    pub requested_signal: SignalSelector,
    #[serde(skip_serializing_if = "Option::is_none")] pub applied_signal: Option<SignalSelector>,
    #[serde(rename = "resolvedModelID", skip_serializing_if = "Option::is_none")]
    pub resolved_model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub representation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub generation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_generations: Option<std::collections::BTreeMap<String, String>>,
    pub scope: SignalScope, pub candidate_origin: String, pub coverage: SignalReadCoverage,
    pub availability: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub reason: Option<String>,
    pub fallback: String, pub elapsed_milliseconds: f64, pub actual_budget: usize,
}
