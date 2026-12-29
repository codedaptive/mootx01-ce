use serde::Deserialize;
use serde_json::Value;

use crate::v2::operation::V2OperationEffect;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CatalogOperation {
    pub(crate) identity: String,
    pub(crate) name: String,
    pub(crate) effect: V2OperationEffect,
    pub(crate) description: String,
    pub(crate) intents: Vec<String>,
    pub(crate) example: Option<Value>,
    pub(crate) input_schema: Value,
    pub(crate) output_schema: Value,
    #[serde(rename = "provenance")]
    _provenance: String,
    pub(crate) requires: Vec<String>,
    pub(crate) read_only: bool,
    pub(crate) destructive: bool,
    pub(crate) open_world: bool,
    #[serde(default)]
    pub(crate) lens_lane_order: Option<u64>,
}
