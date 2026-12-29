//! `received_fact_rows`: whether held rows agree with a fact result's artifact.

use crate::derivations::received_json;
use crate::derivations::{DerivationOutcome, DerivationResult};
use fact_extraction_kit::CanonicalFactValue;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::id_binding::text_id_eq;
use persistence_kit::{Column, RowStore, TypedValue};
use std::collections::BTreeMap;
use super::fields::{eq, text, number, fact_string, fact_bitmap, swift_assertion_raw};
use super::received_canonical_facts::ReceivedCanonicalFacts;
use super::{RECEIVER_LOCAL_OPERATIONAL_BITS, ReceiveError};

/// Whether the rows this device holds agree with a fact result's artifact, so
/// the result may be accepted. Each artifact
/// fact needs a stored row with the same claim. A withdrawn machine row (raw 18)
/// agrees and is never written. A row whose marker and binding name this result
/// must equal the artifact fact on every compared column (operational bits 14
/// and 15 aside; the adjective's access fields may instead equal the held
/// source's, and its state be contested where the artifact's is accepted,
/// `stored_access_agrees`) and, for a typed fact, carry its canonical value. A row whose
/// marker or binding names another result is the identity refresh awaiting this
/// device: it agrees when it is an active-cluster machine row with a binding.
///
/// An artifact that does not decode is `ReceiveError::Invalid`; a storage failure
/// is `Failure`.
pub(crate) fn received_fact_rows(result:&DerivationResult, artifacts:&BTreeMap<String,Vec<u8>>,
    rows:&dyn RowStore)->Result<bool,ReceiveError> {
    if result.outcome == DerivationOutcome::CompleteEmpty { return Ok(true); }
    let (facts,canonical): (Vec<serde_json::Value>,BTreeMap<String,CanonicalFactValue>) =
        if let Some(bytes)=artifacts.get("facts-v1") { (received_json::from_slice(bytes).map_err(|e|ReceiveError::Invalid(e.to_string()))?,BTreeMap::new()) }
        else if let Some(bytes)=artifacts.get("canonical-facts-v1") {
            let payload:ReceivedCanonicalFacts=received_json::from_slice(bytes).map_err(|e|ReceiveError::Invalid(e.to_string()))?;
            (payload.facts,payload.canonical_values)
        } else { return Ok(false); };
    let work_digest=result.work_key.digest().map_err(|e|e.to_string())?;
    let revision_digest=result.work_key.source_revision.digest().map_err(|e|e.to_string())?;
    let ids:Vec<String>=facts.iter().filter_map(|f|fact_string(f,"id").map(str::to_owned)).collect();
    let values=FactCanonicalValueStore::values(rows,&ids).map_err(|e|e.to_string())?;
    for fact in &facts {
        let Some(id)=fact_string(fact,"id") else { return Ok(false); };
        let fact_rows=rows.query("kg_facts",Some(&eq("kg_facts","id",id)),&[],Some(1),None).map_err(|e|e.to_string())?;
        let Some(row)=fact_rows.first() else { return Ok(false); };
        // The claim must match whatever this device holds.
        for column in ["sourceDrawerID","subject","predicate","object","sourceDigest","evidenceQuote"] {
            if text(row,column)!=fact_string(fact,column) { return Ok(false); }
        }
        let machine=text(row,"extractionSchemaVersion").is_some_and(|schema|!schema.is_empty());
        let state=number(row,"adjectiveBitmap").unwrap_or(0) & 63;
        // A withdrawn machine row stays withdrawn and is never written.
        if machine && state==locus_kit::adjectives::State::Withdrawn.raw_value() { continue; }
        let bindings=rows.query("fact_derivation_bindings",Some(&eq("fact_derivation_bindings","id",id)),
            &[],Some(1),None).map_err(|e|e.to_string())?;
        let Some(binding)=bindings.first() else { return Ok(false); };
        if text(row,"derivation_result_id")!=Some(result.result_id.as_str())
            || text(binding,"result_id")!=Some(result.result_id.as_str()) {
            // The marker or the binding names another result: the identity
            // refresh awaiting this device. The two can arrive from different
            // refresh generations (each table syncs on its own, first arrival
            // wins); acceptance repairs both (`DrawerStore::refresh_transferred_facts`).
            // Only within this result's own work key: a typed and an untyped
            // result never take each other's rows.
            if !machine || !locus_kit::adjectives::State::from_raw(state).is_cluster_a() || text(binding,"result_id").is_none()
                || text(binding,"work_key_digest")!=Some(work_digest.as_str()) { return Ok(false); }
            continue;
        }
        for (column,wire) in [("addedBy","addedBy"),
            ("foreignSourceKey","foreignSourceKey"),("foreignRecordID","foreignRecordID"),
            ("extractorProviderID","extractorProviderID"),("extractorModelID","extractorModelID"),
            ("extractorModelVersion","extractorModelVersion"),("extractionSchemaVersion","extractionSchemaVersion"),
            ("searchProjection","searchProjection"),("searchProjectionVersion","searchProjectionVersion")] {
            if text(row,column)!=fact_string(fact,wire) { return Ok(false); }
        }
        // The evidence offsets are required present by the artifact check.
        for field in ["evidenceStart","evidenceEnd","evidenceStartUTF8Byte","evidenceEndUTF8Byte"] {
            if number(row,field) != fact.get(field).and_then(|value|value.as_i64()) { return Ok(false); }
        }
        // An absent bitmap is 0.
        if number(row,"provenanceBitmap") != fact_bitmap(fact,"provenanceBitmap") { return Ok(false); }
        // The adjective agrees through `stored_access_agrees`, against the held
        // source: a source re-grade, the arrival rule and a drawer landing after
        // its facts move the stored access fields (bits 6-23), and a
        // tightening contests a copy the artifact carries accepted (ruling
        // R2 B), while the artifact keeps what it was published under
        // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). The row's recorded filed-access
        // floor is passed too: a re-grade keeps the stricter of the floor and
        // the source, so the stored trust can be the floor's. Every other bit
        // must equal the artifact's.
        // A row with no readable adjective never agrees.
        let Some(stored_adjective) = number(row,"adjectiveBitmap") else { return Ok(false); };
        let artifact_adjective = fact_bitmap(fact,"adjectiveBitmap").unwrap_or(0);
        if stored_adjective != artifact_adjective {
            let source = match fact_string(fact,"sourceDrawerID") {
                Some(id) if !id.is_empty() => rows.query("drawers",Some(&text_id_eq(Column::new("drawers","id"),id)),&[],Some(1),None)
                    .map_err(|e|e.to_string())?.first().and_then(|drawer|number(drawer,"adjectiveBitmap")),
                _ => None,
            };
            let floor = locus_kit::kg_fact::KGFact::access_floor_of(number(row,"operationalBitmap").unwrap_or(0));
            if !locus_kit::fact_source_regrade::stored_access_agrees(stored_adjective, artifact_adjective, source, floor) {
                return Ok(false);
            }
        }
        let local=RECEIVER_LOCAL_OPERATIONAL_BITS;
        if number(row,"operationalBitmap").map(|bits|bits & !local)
            != fact_bitmap(fact,"operationalBitmap").map(|bits|bits & !local) { return Ok(false); }
        // The artifact omits a zero template mask (ADR-037), so absent reads as 0.
        if number(row,"template_bitmap") != Some(fact.get("templateBitmap").and_then(|value|value.as_i64()).unwrap_or(0)) {
            return Ok(false);
        }
        // The artifact uses the reference-date seconds representation;
        // storage timestamps are Unix milliseconds. Compare the same conversion
        // that creates the artifact, without rounding its fractional seconds.
        let filed_at = match row.get("filedAt") {
            Some(TypedValue::Timestamp(value)) => Some(*value as f64 / 1000.0 - 978_307_200.0),
            _ => None,
        };
        if filed_at.is_none() || filed_at != fact.get("filedAt").and_then(|value| value.as_f64()) {
            return Ok(false);
        }
        // These comparisons concern the saved fact, not the source's current
        // lifecycle. Superseding a source does not rewrite its fact artifact.
        if text(binding,"result_id")!=Some(result.result_id.as_str())
            || text(binding,"work_key_digest")!=Some(work_digest.as_str())
            || text(binding,"source_revision_digest")!=Some(revision_digest.as_str()) { return Ok(false); }
        if number(binding,"content_kind").map(|kind|format!("content-kind:{kind}"))
            .as_deref() != Some(result.work_key.source_revision.context_revision.as_str()) { return Ok(false); }
        if let Some(expected)=canonical.get(id) {
            let Some(stored)=values.get(id) else { return Ok(false); };
            // The stored row must be the artifact's value as the publisher
            // stores it (`stored_canonical_value`), with the fact's assertion
            // kind, compared whole: the template payload (its confidences
            // included) and the attribution proof with the rest.
            // Only asserted, inferred and hypothesized facts carry a canonical value,
            // as the artifact validation (`validate_artifact`) requires.
            // Reserved raws read as asserted, via `swift_assertion_raw`.
            let kind = match fact_bitmap(fact,"operationalBitmap").map(swift_assertion_raw) {
                Some(raw @ 0..=2) => locus_kit::kg_fact_operational::KGAssertionKind::from_raw(raw),
                _ => return Ok(false),
            };
            if stored != &crate::derivations::FactDerivationAdapter::stored_canonical_value(expected, kind)? { return Ok(false); }
        }
    }
    Ok(true)
}
