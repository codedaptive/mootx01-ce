//! `decode_canonical_query`: the canonical fact query of a fact search or
//! timeline, with the string-array decoders only it uses.

use std::collections::BTreeSet;

use fact_extraction_kit::shape_catalog::FactShapeCatalog;
use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState};

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::optional_nonempty;

fn string_array(o: &std::collections::BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<Option<Vec<String>>> {
    match o.get(key) {
        None => Ok(None),
        Some(JsonValue::Array(items)) => items.iter().map(|item| match item {
            JsonValue::String(value) if !value.trim().is_empty() => Ok(value.clone()),
            _ => Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must contain non-empty strings."))),
        }).collect::<V2DecodeResult<Vec<_>>>().map(Some),
        _ => Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an array of strings."))),
    }
}

/// A closed-set string array. The first value outside the set is refused
/// with a per-key wording: `noun` is the phrase naming the key
/// ("assertion kind", "fact polarity", "fact modality", "source state").
fn enum_array(o: &std::collections::BTreeMap<String, JsonValue>, key: &str, noun: &str, defaults: &[&str], allowed: &[&str]) -> V2DecodeResult<BTreeSet<String>> {
    let values = string_array(o, key)?.unwrap_or_else(|| defaults.iter().map(|s| (*s).to_owned()).collect());
    if let Some(unknown) = values.iter().find(|v| !allowed.contains(&v.as_str())) {
        return Err(V2InvalidArgument::new(format!("$.{key}"), format!("Unknown {noun} '{}'.", crate::v2::codec::echo(unknown))));
    }
    Ok(values.into_iter().collect())
}

pub(super) fn decode_canonical_query(o: &std::collections::BTreeMap<String, JsonValue>, subject: Option<String>,
    predicate: Option<String>, text_query: Option<String>, object: Option<String>, limit: usize) -> V2DecodeResult<Option<FactQuery>> {
    if !["catalog_id", "shape_id", "predicates", "assertion_kinds", "polarities", "modalities", "source_states", "source_ids", "cursor"]
        .iter().any(|key| o.contains_key(*key)) { return Ok(None); }
    // catalog_id and shape_id are plain strings: an empty one is an
    // unknown catalog or shape, not an empty-value error.
    let catalog_id = optional_string(o, "catalog_id")?.map(str::to_owned).unwrap_or_else(|| FactShapeCatalog::CATALOG_ID.into());
    if catalog_id != FactShapeCatalog::CATALOG_ID {
        return Err(V2InvalidArgument::new("$.catalog_id", "Unknown canonical fact catalog."));
    }
    let shape_id = optional_string(o, "shape_id")?.map(str::to_owned);
    if shape_id.as_ref().is_some_and(|id| FactShapeCatalog::shape(id).is_none()) {
        return Err(V2InvalidArgument::new("$.shape_id", "Unknown canonical fact shape."));
    }
    let mut predicate_ids = string_array(o, "predicates")?.unwrap_or_else(|| {
        FactShapeCatalog::SHAPES.iter().filter(|shape| shape_id.as_ref().map_or(true, |id| id == shape.id))
            .flat_map(|shape| shape.predicates.iter().map(|p| (*p).to_owned())).collect()
    });
    if predicate_ids.is_empty() || predicate_ids.iter().any(|p| FactShapeCatalog::shape_for_predicate(p).is_none()) {
        return Err(V2InvalidArgument::new("$.predicates", "Expected known canonical fact predicates."));
    }
    predicate_ids.sort(); predicate_ids.dedup();
    let assertion_kinds = enum_array(o, "assertion_kinds", "assertion kind", &["asserted"], &["asserted", "inferred", "hypothesized", "contradicted"])?;
    let polarities = enum_array(o, "polarities", "fact polarity", &["positive"], &["positive", "negative", "unknown"])?;
    let modalities = enum_array(o, "modalities", "fact modality", &["factual", "quoted"], &["factual", "quoted", "hypothetical", "uncertain"])?;
    let source_states = enum_array(o, "source_states", "source state", &["current"], &["current", "superseded"])?
        .into_iter().map(|s| if s == "current" { FactSourceState::Current } else { FactSourceState::Superseded }).collect();
    let scope = match string_array(o, "source_ids")? {
        None => FactSourceScope::Estate,
        Some(mut ids) => { ids.sort(); ids.dedup(); FactSourceScope::SourceIDs(ids) },
    };
    Ok(Some(FactQuery { catalog_id, shape_id, predicate_ids, subject, scope, source_states,
        assertion_kinds, polarities, modalities, limit, cursor: optional_nonempty(o, "cursor")?, text_query, object, predicate, max_fact_sensitivity: None, exportable_facts_only: false, template_mask: None, review_state: None, event_after: None, event_before: None }))
}
