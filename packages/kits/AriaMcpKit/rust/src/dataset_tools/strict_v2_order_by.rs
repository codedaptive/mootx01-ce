//! `strict_v2_order_by`: the strict v2 `order_by` list to order clauses.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use persistence_kit::predicate::{OrderClause, OrderDirection};
use persistence_kit::types::Column;
use persistence_kit::validate_sql_identifier;

pub(super) fn strict_v2_order_by(
    value: Option<&[JsonValue]>,
    table_name: &str,
    schema: &BTreeMap<String, String>,
) -> Result<Vec<OrderClause>, String> {
    value.unwrap_or_default().iter().map(|value| {
        let object = match value { JsonValue::Object(object) => object, _ => return Err("dataset order_by entries must be objects".to_owned()) };
        if object.keys().any(|key| key != "col" && key != "dir") { return Err("dataset order_by contains an unknown field".to_owned()); }
        let column = object.get("col").and_then(JsonValue::as_str)
            .ok_or_else(|| "dataset order_by requires col".to_owned())?;
        validate_sql_identifier(column).map_err(|_| "invalid dataset order_by column".to_owned())?;
        if !schema.contains_key(column) { return Err("unknown dataset order_by column".to_owned()); }
        let direction = match object.get("dir") {
            None => OrderDirection::Ascending,
            Some(JsonValue::String(direction)) if direction == "asc" => OrderDirection::Ascending,
            Some(JsonValue::String(direction)) if direction == "desc" => OrderDirection::Descending,
            _ => return Err("dataset order_by dir must be asc or desc".to_owned()),
        };
        Ok(OrderClause::new(Column::new(table_name, column), direction))
    }).collect()
}
