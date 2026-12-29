use serde_json::{json, Value};

use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;

use serving_lib::JSONRPCError;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::{refusal, success, V2OperationalRefusal, V2ResultMeta};

use super::level_json::level_json;
use super::table::table;
use super::{levels, text, V2FactQualityLevelStatusRequest, V2KindLevel, FACT_QUALITY_LEVEL_STATUS_TOOL};

/// Report every kind's level in the served estate. Reads only.
pub fn execute_status(
    _request: V2FactQualityLevelStatusRequest,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    match table(registry)?.map(|table| table.quality_level_rows()) {
        Some(Ok(rows)) => render(&levels(&rows, &FactQualityLevelSetting::KINDS), meta),
        _ => Ok(refusal(FACT_QUALITY_LEVEL_STATUS_TOOL, &V2OperationalRefusal {
            code: "fact_quality_level_unavailable".to_owned(),
            message: "The estate preferences could not be read.".to_owned(),
            retryable: true,
            recovery: None,
        }, meta)),
    }
}

/// The status envelope for `levels`: data `{"levels": [{kind, level, origin}, ...]}`
/// in kind order.
fn render(levels: &[V2KindLevel], meta: &V2ResultMeta) -> Result<Value, JSONRPCError> {
    let rows: Vec<Value> = levels.iter().map(level_json).collect();
    success(FACT_QUALITY_LEVEL_STATUS_TOOL, &json!({"levels": rows}), meta, &text(levels)).map_err(jsonrpc_internal)
}
