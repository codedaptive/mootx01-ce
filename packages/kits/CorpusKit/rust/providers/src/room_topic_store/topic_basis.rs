//! The room basis payload a build writes and the reads decode: `TopicBasis`
//! with its members and chests.

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct TopicMember {
    pub(super) id: String, pub(super) chest_id: String, pub(super) revision: i64, pub(super) digest: String,
    #[serde(default)] pub(super) state: Option<i64>, #[serde(default)] pub(super) tier: Option<i64>,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct TopicChest { pub(super) id: String, pub(super) members: Vec<String>, pub(super) vector: Vec<f32> }
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct TopicBasis {
    pub(super) membership_revision: String, pub(super) vocabulary: Vec<String>, pub(super) terms_by_topic: Vec<Vec<f32>>,
    pub(super) members: Vec<TopicMember>, pub(super) chests: Vec<TopicChest>,
}
