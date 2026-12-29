//! `strict_v2_predicate`: the strict v2 `where` grammar to a storage predicate, with its comparison-value check.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::validate_sql_identifier;

use super::json_value_to_typed;

pub(super) fn strict_v2_predicate(
    value: &BTreeMap<String, JsonValue>,
    table_name: &str,
    schema: &BTreeMap<String, String>,
    depth: usize,
    nodes: &mut usize,
) -> Result<StoragePredicate, String> {
    if depth > 8 { return Err("dataset predicate exceeds maximum depth".to_owned()); }
    *nodes += 1;
    if *nodes > 128 { return Err("dataset predicate exceeds maximum node count".to_owned()); }
    if value.len() == 1 {
        if let Some(JsonValue::Array(children)) = value.get("and") {
            if children.is_empty() { return Err("dataset predicate compound must not be empty".to_owned()); }
            return Ok(StoragePredicate::And(children.iter().map(|child| match child {
                JsonValue::Object(child) => strict_v2_predicate(child, table_name, schema, depth + 1, nodes),
                _ => Err("dataset predicate compound values must be objects".to_owned()),
            }).collect::<Result<Vec<_>, _>>()?));
        }
        if let Some(JsonValue::Array(children)) = value.get("or") {
            if children.is_empty() { return Err("dataset predicate compound must not be empty".to_owned()); }
            return Ok(StoragePredicate::Or(children.iter().map(|child| match child {
                JsonValue::Object(child) => strict_v2_predicate(child, table_name, schema, depth + 1, nodes),
                _ => Err("dataset predicate compound values must be objects".to_owned()),
            }).collect::<Result<Vec<_>, _>>()?));
        }
    }
    let column = value.get("col").and_then(JsonValue::as_str)
        .ok_or_else(|| "dataset predicate comparison requires a column".to_owned())?;
    let operation = value.get("op").and_then(JsonValue::as_str)
        .ok_or_else(|| "dataset predicate comparison requires an operator".to_owned())?;
    validate_sql_identifier(column).map_err(|_| "invalid dataset predicate column".to_owned())?;
    let data_type = schema.get(column).ok_or_else(|| "unknown dataset predicate column".to_owned())?;
    let storage_column = Column::new(table_name, column);
    match operation {
        "is_null" | "is_not_null" => {
            if value.len() != 2 || value.contains_key("val") { return Err("dataset null predicate must contain only col and op".to_owned()); }
            Ok(if operation == "is_null" { StoragePredicate::IsNull(storage_column) } else { StoragePredicate::IsNotNull(storage_column) })
        }
        "eq" | "neq" | "lt" | "lte" | "gt" | "gte" => {
            if value.len() != 3 { return Err("dataset comparison predicate must contain only col, op, and val".to_owned()); }
            let raw = value.get("val").ok_or_else(|| "dataset comparison predicate requires val".to_owned())?;
            let typed = strict_v2_predicate_value(raw, data_type, operation)?;
            Ok(match operation {
                "eq" => StoragePredicate::Eq(storage_column, typed),
                "neq" => StoragePredicate::Neq(storage_column, typed),
                "lt" => StoragePredicate::Lt(storage_column, typed),
                "lte" => StoragePredicate::Lte(storage_column, typed),
                "gt" => StoragePredicate::Gt(storage_column, typed),
                "gte" => StoragePredicate::Gte(storage_column, typed),
                _ => unreachable!(),
            })
        }
        _ => Err("unknown dataset predicate operator".to_owned()),
    }
}

fn strict_v2_predicate_value(
    value: &JsonValue,
    data_type: &str,
    operation: &str,
) -> Result<TypedValue, String> {
    if matches!(value, JsonValue::Null | JsonValue::Array(_) | JsonValue::Object(_)) {
        return Err("dataset comparison values must be non-null scalars".to_owned());
    }
    match data_type {
        "BOOL" => {
            if !matches!(operation, "eq" | "neq") || !matches!(value, JsonValue::Bool(_)) {
                return Err("boolean columns permit only boolean eq or neq predicates".to_owned());
            }
        }
        "INT" => if !matches!(value, JsonValue::Integer(_)) {
            return Err("integer columns require an integer comparison value".to_owned());
        },
        "FLOAT" => if !matches!(value, JsonValue::Integer(_) | JsonValue::Double(_)) {
            return Err("numeric columns require a numeric comparison value".to_owned());
        },
        _ => if !matches!(value, JsonValue::String(_)) {
            return Err("text columns require a string comparison value".to_owned());
        },
    }
    Ok(json_value_to_typed(value, None))
}
