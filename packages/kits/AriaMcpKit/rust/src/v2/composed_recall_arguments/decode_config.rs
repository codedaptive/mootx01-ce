use cognition_kit::composed_recall::{ComposedRecallConfig, GatherCombine};

use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::defaults;
use super::object::Object;
use super::optional_positive::optional_positive;
use super::optional_string::optional_string;
use super::refuse::refuse;
use super::refuse_allowed::refuse_allowed;
use super::select::select;
use super::sequence::sequence;
use super::source::source;

/// Decode the argument object (already admitted by the request's key
/// grammar) to the recipe configuration. Anchor ids come back canonical
/// lowercase; the tunnel read matches them against either stored spelling.
pub fn decode_config(arguments: &Object) -> V2DecodeResult<ComposedRecallConfig> {
    let query = match arguments.get("query") {
        Some(JsonValue::String(query)) => query.clone(),
        _ => return Err(refuse("query", "must be a string")),
    };
    let gather_items = match arguments.get("gather") {
        None => return Err(refuse("gather", "is required")),
        Some(value) => value.as_array().ok_or_else(|| refuse("gather", "must be an array"))?,
    };
    if gather_items.is_empty() {
        return Err(refuse("gather", "names no source; at least one is required"));
    }
    let gather = gather_items
        .iter()
        .enumerate()
        .map(|(index, item)| source(item, &format!("gather[{index}]")))
        .collect::<V2DecodeResult<Vec<_>>>()?;
    let combine = match optional_string(arguments, "combine", "combine")? {
        None => defaults::COMBINE,
        Some("union") => GatherCombine::Union,
        Some("intersect") => GatherCombine::Intersect,
        Some("feed") => GatherCombine::Feed,
        Some(_) => return Err(refuse_allowed("combine", "must be one of: union, intersect, feed", &["union", "intersect", "feed"])),
    };
    let sequence = sequence(arguments.get("sequence").ok_or_else(|| refuse("sequence", "is required"))?)?;
    let select = select(arguments.get("select").ok_or_else(|| refuse("select", "is required"))?)?;
    let limit = optional_positive(arguments, "limit", "limit")?.unwrap_or(defaults::LIMIT);
    let unit_budget_chars =
        optional_positive(arguments, "unit_budget_chars", "unit_budget_chars")?.unwrap_or(defaults::UNIT_BUDGET_CHARS);
    Ok(ComposedRecallConfig { query, gather, combine, sequence, select, limit, unit_budget_chars })
}
