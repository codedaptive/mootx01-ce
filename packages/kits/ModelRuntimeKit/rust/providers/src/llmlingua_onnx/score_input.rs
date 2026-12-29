use super::*;

#[derive(Deserialize)]
pub(super) struct ScoreInput { pub(super) ids: Vec<u32>, #[serde(default)] pub(super) attention_mask: Option<Vec<u32>> }
