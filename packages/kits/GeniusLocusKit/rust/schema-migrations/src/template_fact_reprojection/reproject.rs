// The per-row template-fact re-projection the pass applies to each canonical row.

use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::{template_canonical, template_projection, FactSearchProjection, FactTemplateLibrary, FactTemplatePayload};
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::adjectives::State;
use locus_kit::kg_fact::KGFact;
use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate, StorageRow, TypedValue};

use super::failure::failure;
use super::{TemplateFactReprojectionError, TemplateFactReprojectionReport};

pub(super) fn reproject(row: &StorageRow, fact_id: &str, storage: &Arc<dyn Storage>, library: &FactTemplateLibrary,
    report: &mut TemplateFactReprojectionReport) -> Result<(), TemplateFactReprojectionError> {
    // SQLite reports JSON's physical BLOB storage on a reopened estate.
    let bytes = match row.get("canonical_payload") {
        Some(TypedValue::Json(bytes) | TypedValue::Blob(bytes)) => bytes,
        _ => return Ok(()),
    };
    // The shared decoder and identity check, as readers apply them: a row they
    // skip (another shape, or columns that disagree with the payload) is left
    // exactly as it is. An earlier-encoding row is converted by the canonical
    // payload convergence that runs first, or readers skip it.
    let Some(stored) = FactCanonicalValueStore::decode_payload(bytes)
        .filter(|value| FactCanonicalValueStore::identity_columns_match(&row.values, value)) else { return Ok(()) };
    let Some(stored_payload) = stored.template_payload.clone() else { return Ok(()) };
    report.examined += 1;
    let mut payload: FactTemplatePayload =
        serde_json::from_value(serde_json::to_value(&stored_payload).map_err(failure)?).map_err(failure)?;
    let Some(definition) = library.templates.get(&payload.template) else {
        report.missing_template += 1;
        return Ok(());
    };
    let converted = definition.converted_fields(&payload.fields);
    if let Some(fields) = &converted {
        // A converted payload holds the installed library's fields, so it takes
        // that library's digest: its v3 digest would fail the storage guard
        // against the library it now matches. A payload only re-projected
        // keeps its fields and its digest.
        payload.fields = fields.clone();
        payload.library_digest = library.digest.clone();
    }
    let (subject, predicate, object) = template_projection(&payload, library);
    let Some(value) = template_canonical(payload.clone(), library) else {
        report.unprojectable += 1;
        return Ok(());
    };
    let fact_predicate = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(fact_id.into()));
    let Some(fact) = storage.row_store().query("kg_facts", Some(&fact_predicate), &[], Some(1), None)
        .map_err(failure)?.into_iter().next() else {
        report.missing_fact += 1;
        return Ok(());
    };
    let accepted = match fact.get("derivation_result_id") {
        Some(TypedValue::Text(result_id)) if !result_id.is_empty() => storage.row_store().count("derivation_acceptance",
            Some(&StoragePredicate::Eq(Column::new("derivation_acceptance", "result_id"), TypedValue::Text(result_id.clone()))))
            .map_err(failure)? > 0,
        _ => false,
    };
    if !accepted {
        report.awaiting_acceptance += 1;
        return Ok(());
    }
    let search_projection = FactSearchProjection::build(&subject, &predicate, &object, &[]);
    let mut fact_values = BTreeMap::from([
        ("subject".to_string(), TypedValue::Text(subject)),
        ("predicate".to_string(), TypedValue::Text(predicate)),
        ("object".to_string(), TypedValue::Text(object)),
        ("searchProjection".to_string(), TypedValue::Text(search_projection)),
    ]);
    // The fact's two span vectors (GENIUSLOCUSKIT_SPEC § FACT_VECTORS) encode
    // its subject and its predicate + object. A rewritten triple makes them
    // stale, so the rewrite clears operational bit 14 (`KGFact::FACT_VECTORS_INDEXED_FLAG`)
    // and the span-encode duty re-encodes the fact under the active encoder.
    // Only the triple matters here: a change to the search projection or the
    // canonical row alone leaves the vectors current, and every other
    // operational bit is kept. Only a fact whose public typed state is Cluster A
    // is live: on a retired fact bit 14 means its vector rows still await deletion by the
    // retired-fact sweep, and clearing it would orphan them.
    let triple_changed = ["subject", "predicate", "object"].iter().any(|k| fact.get(*k) != fact_values.get(*k));
    // The columns are typed BITMAP; a row written as a plain integer reads the same.
    let int64 = |column: &str| match fact.get(column) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => Some(*value),
        _ => None,
    };
    let bitmap = int64("operationalBitmap");
    let active = State::from_raw(int64("adjectiveBitmap").unwrap_or(0) & 0x3F).is_cluster_a();
    if let (true, true, Some(bitmap)) = (active, triple_changed, bitmap) {
        if bitmap & KGFact::FACT_VECTORS_INDEXED_FLAG != 0 {
            fact_values.insert("operationalBitmap".to_string(), TypedValue::Bitmap(bitmap & !KGFact::FACT_VECTORS_INDEXED_FLAG));
        }
    }
    let template_payload = if converted.is_some() {
        serde_json::from_value(serde_json::to_value(&payload).map_err(failure)?).map_err(failure)?
    } else {
        stored_payload
    };
    let canonical = KGFactCanonicalValue {
        catalog_id: value.catalog_id, catalog_digest: value.catalog_digest,
        shape_id: value.shape_id, predicate_id: value.predicate_id,
        normalized_value: value.normalized_value, template_payload: Some(template_payload),
        ..stored.clone()
    };
    if fact_values.iter().all(|(k, v)| fact.get(k) == Some(v)) && canonical == stored {
        report.unchanged += 1;
        return Ok(());
    }
    storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
        let rows = transaction.row_store();
        rows.update("kg_facts", fact_values.clone(), &fact_predicate)?;
        FactCanonicalValueStore::insert(rows.as_ref(), fact_id, &canonical)
    }).map_err(failure)?;
    report.rewritten += 1;
    if converted.is_some() {
        report.converted += 1;
    }
    Ok(())
}
