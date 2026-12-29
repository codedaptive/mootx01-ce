// signal_read/signal_topic_evidence.rs — SignalTopicEvidence, the topic behind a container
// item.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalTopicEvidence {
    pub labels: Vec<String>, pub topic_space: String, pub member_source_ids: Vec<String>,
}
