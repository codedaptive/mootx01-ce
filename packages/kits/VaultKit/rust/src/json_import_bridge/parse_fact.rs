use std::collections::BTreeSet;

use crate::error::VaultKitError;

use super::err::err;
use super::JsonSeedFact;

// Closed key vocabulary (rigid schema: unknown keys are hard errors,
// because a misspelled optional key silently changing an estate is exactly
// the partial-damage class this lane exists to eliminate).
const FACT_KEYS: [&str; 4] = ["subject", "predicate", "object", "record_id"];

pub(super) fn parse_fact(
    element: &serde_json::Value,
    index: usize,
    record_ids: &BTreeSet<String>,
) -> Result<JsonSeedFact, VaultKitError> {
    let object = element
        .as_object()
        .ok_or_else(|| err(format!("fact[{index}]: must be a JSON object")))?;
    let at = format!("fact[{index}]");
    if let Some(unknown) = object.keys().find(|k| !FACT_KEYS.contains(&k.as_str())) {
        return Err(err(format!(
            "{at}: unknown key \"{unknown}\" — schema v1 fact keys are subject, predicate, object, record_id"
        )));
    }
    // Required-and-non-empty, in a fixed field order so the first offender
    // is deterministic.
    let mut fields: Vec<String> = Vec::with_capacity(4);
    for key in ["subject", "predicate", "object", "record_id"] {
        match object.get(key).and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => fields.push(s.to_string()),
            _ => return Err(err(format!("{at}: {key} is missing or empty"))),
        }
    }
    let record_id = fields[3].clone();
    if !record_ids.contains(&record_id) {
        return Err(err(format!(
            "{at}: record_id \"{record_id}\" does not resolve to a record id in this file"
        )));
    }
    Ok(JsonSeedFact {
        subject: fields[0].clone(),
        predicate: fields[1].clone(),
        object: fields[2].clone(),
        record_id,
    })
}
