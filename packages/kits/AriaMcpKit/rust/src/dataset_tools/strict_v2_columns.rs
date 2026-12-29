//! `strict_v2_columns`: the strict v2 projection list to column names.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use persistence_kit::validate_sql_identifier;

pub(super) fn strict_v2_columns(
    value: Option<&[JsonValue]>,
    schema: &BTreeMap<String, String>,
) -> Result<Option<Vec<String>>, String> {
    let Some(values) = value else { return Ok(None); };
    if values.is_empty() { return Ok(None); }
    let columns: Vec<String> = values.iter().map(|value| {
        let column = value.as_str().ok_or_else(|| "dataset projection columns must be strings".to_owned())?;
        validate_sql_identifier(column).map_err(|_| "invalid dataset projection column".to_owned())?;
        schema.contains_key(column).then_some(column.to_owned())
            .ok_or_else(|| "unknown dataset projection column".to_owned())
    }).collect::<Result<_, _>>()?;
    Ok(Some(columns))
}
