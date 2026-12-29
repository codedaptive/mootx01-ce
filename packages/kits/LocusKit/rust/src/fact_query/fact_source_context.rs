use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct FactSourceContext {
    pub source_id: String,
    pub source_revision: String,
    pub current_state: FactSourceState,
    pub visible_successor_ids: Vec<String>,
    pub source_timestamp: i64,
    pub evidence_available: bool,
}
