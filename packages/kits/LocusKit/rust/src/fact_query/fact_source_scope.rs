use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case", tag="kind", content="source_ids")]
pub enum FactSourceScope { Estate, SourceIDs(Vec<String>) }
