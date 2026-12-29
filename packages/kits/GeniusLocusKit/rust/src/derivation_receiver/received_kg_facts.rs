//! `received_kg_facts`: a fact result's artifact read as `KGFact` values.

use crate::derivations::received_json;
use fact_extraction_kit::CanonicalFactValue;
use std::collections::BTreeMap;
use super::fields::{fact_string, missing_required_fact_key};
use super::received_canonical_facts::ReceivedCanonicalFacts;

/// The facts and canonical values of a fact result's artifact, as `KGFact`
/// values: the wire form `fact_artifact_bytes` writes, with `filedAt` in
/// reference-date seconds. Decoded through
/// `received_json`, so an artifact that names a key twice is an error.
pub(super) fn received_kg_facts(artifacts:&BTreeMap<String,Vec<u8>>)
    -> Result<(Vec<locus_kit::kg_fact::KGFact>,BTreeMap<String,CanonicalFactValue>),String> {
    let (values,canonical): (Vec<serde_json::Value>,BTreeMap<String,CanonicalFactValue>) =
        if let Some(bytes)=artifacts.get("facts-v1") { (received_json::from_slice(bytes).map_err(|e|e.to_string())?,BTreeMap::new()) }
        else if let Some(bytes)=artifacts.get("canonical-facts-v1") {
            let payload:ReceivedCanonicalFacts=received_json::from_slice(bytes).map_err(|e|e.to_string())?;
            (payload.facts,payload.canonical_values)
        } else { return Ok((Vec::new(),BTreeMap::new())); };
    let integer=|value:&serde_json::Value,field:&str| value.get(field).and_then(|v|v.as_i64()).unwrap_or(0);
    let string=|value:&serde_json::Value,field:&str| fact_string(value,field).unwrap_or("").to_owned();
    let mut facts=Vec::with_capacity(values.len());
    for value in &values {
        // A required key is never read as "" or 0.
        if let Some(key)=missing_required_fact_key(value) { return Err(format!("received fact missing required key {key}")); }
        let filed_at=value.get("filedAt").and_then(|v|v.as_f64())
            .map(|seconds|substrate_types::epoch_millis::epoch_millis_from_secs(seconds+978_307_200.0))
            .ok_or("received fact missing required key filedAt")?;
        let mut fact=locus_kit::kg_fact::KGFact::new(string(value,"id"),string(value,"subject"),
            string(value,"predicate"),string(value,"object"),string(value,"sourceDrawerID"),filed_at);
        fact.added_by=string(value,"addedBy");
        fact.foreign_source_key=string(value,"foreignSourceKey");
        fact.foreign_record_id=string(value,"foreignRecordID");
        fact.evidence_quote=string(value,"evidenceQuote");
        fact.evidence_start=integer(value,"evidenceStart");
        fact.evidence_end=integer(value,"evidenceEnd");
        fact.evidence_start_utf8_byte=integer(value,"evidenceStartUTF8Byte");
        fact.evidence_end_utf8_byte=integer(value,"evidenceEndUTF8Byte");
        fact.source_digest=string(value,"sourceDigest");
        fact.extractor_provider_id=string(value,"extractorProviderID");
        fact.extractor_model_id=string(value,"extractorModelID");
        fact.extractor_model_version=string(value,"extractorModelVersion");
        fact.extraction_schema_version=string(value,"extractionSchemaVersion");
        fact.search_projection=string(value,"searchProjection");
        fact.search_projection_version=string(value,"searchProjectionVersion");
        fact.adjective_bitmap=integer(value,"adjectiveBitmap");
        fact.operational_bitmap=integer(value,"operationalBitmap");
        fact.provenance_bitmap=integer(value,"provenanceBitmap");
        fact.template_bitmap=integer(value,"templateBitmap");
        facts.push(fact);
    }
    Ok((facts,canonical))
}
