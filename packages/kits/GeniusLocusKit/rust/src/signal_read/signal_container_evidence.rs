// signal_read/signal_container_evidence.rs — SignalContainerEvidence, the sources behind a
// container item.

use super::SignalReadItem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalContainerEvidence {
    pub distinct_source_count: usize,
    pub span_count: usize,
    pub representative_sources: Vec<SignalReadItem>,
}
