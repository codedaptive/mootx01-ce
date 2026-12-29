//! `impl V2DatasetQueryRequest`: decode, with the predicate and sort checks
//! only it uses.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_uuid, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::optional_array;
use super::V2DatasetQueryRequest;

impl V2DatasetQueryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(value, ["dataset_id", "where", "order_by", "limit", "columns", "estate_id"])?;
        let limit = optional_integer(o, "limit")?.map(|n| {
            usize::try_from(n).ok().filter(|value| (1..=1_000).contains(value)).ok_or_else(|| V2InvalidArgument::new("$.limit", "limit must be between 1 and 1000."))
        }).transpose()?;
        let where_clause = optional_object(o, "where")?;
        if let Some(predicate) = &where_clause {
            let mut nodes = 0;
            validate_dataset_predicate(&JsonValue::Object(predicate.clone()), 1, &mut nodes, "$.where")?;
        }
        let order_by = optional_array(o, "order_by")?;
        if let Some(order) = &order_by { validate_dataset_order(order)?; }
        let columns = optional_array(o, "columns")?;
        if let Some(columns) = &columns {
            if !columns.iter().all(|column| matches!(column, JsonValue::String(value) if !value.is_empty())) {
                return Err(V2InvalidArgument::new("$.columns", "Argument 'columns' entries must be non-empty strings."));
            }
        }
        Ok(Self {
            dataset_id: required_uuid(o, "dataset_id")?, where_clause,
            order_by, limit, columns,
            estate_id: optional_uuid(o, "estate_id")?,
        })
    }
}

fn optional_object(o: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<Option<BTreeMap<String, JsonValue>>> {
    match o.get(key) { None => Ok(None), Some(JsonValue::Object(value)) => Ok(Some(value.clone())), Some(_) => Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an object."))) }
}

/// Validate a dataset predicate: a fixed check order, each refusal at its own
/// path with its own message.
fn validate_dataset_predicate(
    value: &JsonValue,
    depth: usize,
    nodes: &mut usize,
    path: &str,
) -> V2DecodeResult<()> {
    if depth > 8 {
        return Err(V2InvalidArgument::new(path, "Dataset predicates may be at most 8 levels deep."));
    }
    *nodes += 1;
    if *nodes > 128 {
        return Err(V2InvalidArgument::new(path, "Dataset predicates may contain at most 128 nodes."));
    }
    let JsonValue::Object(object) = value else {
        return Err(V2InvalidArgument::new(path, "Dataset predicates must be objects."));
    };

    for compound in ["and", "or"] {
        if let Some(value) = object.get(compound) {
            let children = value.as_array().filter(|children| object.len() == 1 && !children.is_empty())
                .ok_or_else(|| V2InvalidArgument::new(path,
                    format!("Compound predicates must contain only one non-empty '{compound}' array.")))?;
            for (index, child) in children.iter().enumerate() {
                validate_dataset_predicate(child, depth + 1, nodes, &format!("{path}.{compound}[{index}]"))?;
            }
            return Ok(());
        }
    }

    let column = object.get("col").and_then(JsonValue::as_str).filter(|column| !column.is_empty());
    let operation = object.get("op").and_then(JsonValue::as_str);
    let (Some(_), Some(operation)) = (column, operation) else {
        return Err(V2InvalidArgument::new(path, "Leaf predicates require non-empty col and op strings."));
    };
    if matches!(operation, "is_null" | "is_not_null") {
        if object.len() != 2 {
            return Err(V2InvalidArgument::new(path, "Null predicates accept col and op only."));
        }
        return Ok(());
    }
    if !matches!(operation, "eq" | "neq" | "lt" | "lte" | "gt" | "gte")
        || object.len() != 3
        || !object.contains_key("val")
    {
        return Err(V2InvalidArgument::new(path, "Comparison predicates require exactly col, op, and val."));
    }
    match object.get("val").expect("validated comparison value") {
        JsonValue::String(_) | JsonValue::Integer(_) | JsonValue::Double(_) => Ok(()),
        JsonValue::Bool(_) if matches!(operation, "eq" | "neq") => Ok(()),
        _ => Err(V2InvalidArgument::new(
            format!("{path}.val"),
            "Comparison values must be non-null scalars; booleans support eq or neq only.",
        )),
    }
}

/// Validate the dataset `order` argument.
fn validate_dataset_order(values: &[JsonValue]) -> V2DecodeResult<()> {
    for (index, value) in values.iter().enumerate() {
        let path = format!("$.order_by[{index}]");
        let valid = value.as_object().is_some_and(|object| {
            object.keys().all(|key| key == "col" || key == "dir")
                && matches!(object.get("col"), Some(JsonValue::String(value)) if !value.is_empty())
        });
        if !valid {
            return Err(V2InvalidArgument::new(&path, "Sort entries require a non-empty col and optional dir."));
        }
        if let Some(direction) = value.as_object().and_then(|object| object.get("dir")) {
            if !matches!(direction, JsonValue::String(value) if matches!(value.as_str(), "asc" | "desc")) {
                return Err(V2InvalidArgument::new(format!("{path}.dir"), "Sort direction must be asc or desc."));
            }
        }
    }
    Ok(())
}
