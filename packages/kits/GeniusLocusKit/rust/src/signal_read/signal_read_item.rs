// signal_read/signal_read_item.rs — SignalReadItem, one returned source or container.

use super::{SignalContainerEvidence, SignalTopicEvidence};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalReadItem {
    pub id: String, pub room: String, pub content: String, pub score: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<SignalContainerEvidence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<SignalTopicEvidence>,
}
