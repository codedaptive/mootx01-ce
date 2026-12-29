use fact_extraction_kit::{
    CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer, CanonicalFactPolarity, FactAssertionKind,
    FactCandidate, FactExtractionError, ShapedFactRequest,
};
use std::collections::BTreeSet;

use super::literal_complete_generic_fact::literal_complete_generic_fact;
use super::literal_fact::literal_fact;
use super::native_fields::native_fields;
use super::TinyFactTemplateAdapter;

impl TinyFactTemplateAdapter {
    pub(super) fn parse(raw: &str, predicates: &BTreeSet<String>, maximum: usize, request: &ShapedFactRequest)
        -> Result<(Vec<(FactCandidate, fact_extraction_kit::CanonicalFactValue)>, Vec<String>, BTreeSet<String>), FactExtractionError> {
        let root: serde_json::Value = serde_json::from_str(raw)
            .map_err(|error| FactExtractionError::MalformedResponse(error.to_string()))?;
        let native = root.as_object().ok_or_else(|| FactExtractionError::MalformedResponse("top-level output is not an object".into()))?;
        let mut object = serde_json::Map::new();
        for (key, value) in native {
            let predicate = predicates.iter().find(|p| p.as_str() == key || native_fields(p).0 == key || crate::specialized_fact_templates::tiny_topic(request,p) == *key)
                .ok_or_else(|| FactExtractionError::MalformedResponse("unknown native relation".into()))?;
            if object.insert(predicate.clone(), value.clone()).is_some() {
                return Err(FactExtractionError::MalformedResponse("duplicated native relation".into()));
            }
        }
        let mut result = Vec::new();
        let missing = predicates.iter().filter(|key| !object.contains_key(*key)).cloned().collect::<BTreeSet<_>>();
        let mut rejected = missing.iter().map(|key| format!("missing_relation:{key}")).collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        for predicate in predicates.difference(&missing) {
            let rows = object[predicate].as_array().ok_or_else(|| FactExtractionError::MalformedResponse("relation value is not an array".into()))?;
            for row in rows {
                let Some(fields) = row.as_object() else { rejected.push("malformed_candidate_fields".into()); continue; };
                let (_, subject_key, value_key) = native_fields(predicate);
                let value_key=if fields.contains_key(value_key) {value_key}else{"value"};
                if fields.len() == 2 && fields.contains_key(subject_key) && fields.contains_key(value_key) {
                    // Only a wholly absent native row is an empty result; partial claims remain rejected.
                    if fields.values().all(|value| value.as_str() == Some("")) { continue; }
                    let pair = fields[subject_key].as_str().or_else(||fields[subject_key].is_null().then_some("")).zip(fields[value_key].as_str());
                    let Some((subject, value)) = pair.filter(|(_,v)| !v.is_empty()) else {
                        rejected.push("missing_required_verbatim_field".into()); continue;
                    };
                    match literal_fact(subject, predicate, value, request).or_else(|reason| {
                        if predicate == "other_fact" { literal_complete_generic_fact(subject, value, request) }
                        else { Err(reason) }
                    }) {
                        Ok((candidate, canonical)) => {
                            let identity = [&candidate.subject,&candidate.predicate,&candidate.object,&candidate.evidence_quote]
                                .iter().map(|s|s.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\0");
                            if seen.insert(identity) {
                                if result.len() >= maximum { return Err(FactExtractionError::NeedsSubdivision("shaped fact budget is saturated".into())); }
                                result.push((candidate,canonical));
                            }
                            else { rejected.push("duplicate_model_candidate".into()); }
                        },
                        Err(reason) => rejected.push(reason),
                    }
                    continue;
                }
                if fields.keys().any(|key| !["subject","object","evidence","assertionKind","polarity","modality","attribution"].contains(&key.as_str())) {
                    rejected.push("malformed_candidate_fields".into()); continue;
                }
                let required = ["subject", "object", "evidence", "polarity", "modality", "assertionKind"];
                if required.iter().any(|key| fields.get(*key).and_then(serde_json::Value::as_str).is_none())
                    || fields.get("attribution").is_some_and(|value| !value.is_string() && !value.is_null()) {
                    rejected.push("malformed_candidate_fields".into()); continue;
                }
                let get = |key: &str| fields[key].as_str().unwrap().to_owned();
                let subject = get("subject"); let object = get("object"); let evidence = get("evidence");
                if subject.is_empty() || object.is_empty() || evidence.is_empty() {
                    rejected.push("missing_required_verbatim_field".into()); continue;
                }
                let polarity = match get("polarity").as_str() {
                    "positive" => CanonicalFactPolarity::Positive, "negative" => CanonicalFactPolarity::Negative,
                    "unknown" => CanonicalFactPolarity::Unknown, _ => { rejected.push("unresolved_polarity_or_modality".into()); continue; },
                };
                let modality = match get("modality").as_str() {
                    "factual" => CanonicalFactModality::Factual, "quoted" => CanonicalFactModality::Quoted,
                    "hypothetical" => CanonicalFactModality::Hypothetical, "uncertain" => CanonicalFactModality::Uncertain,
                    _ => { rejected.push("unresolved_polarity_or_modality".into()); continue; },
                };
                let assertion_kind = match get("assertionKind").as_str() {
                    "asserted" => FactAssertionKind::Asserted,
                    "inferred" => FactAssertionKind::Inferred,
                    "hypothesized" => FactAssertionKind::Hypothesized,
                    _ => { rejected.push("unresolved_assertion_kind".into()); continue; },
                };
                let candidate = FactCandidate { subject, predicate: predicate.clone(), object, evidence_quote: evidence,
                    confidence: 0.5, assertion_kind, search_aliases: Vec::new(), source_attribution_proof:None };
                let identity=[&candidate.subject,&candidate.predicate,&candidate.object,&candidate.evidence_quote]
                    .iter().map(|value|value.split_whitespace().collect::<Vec<_>>().join(" "))
                    .collect::<Vec<_>>().join("\0");
                if !seen.insert(identity) { rejected.push("duplicate_model_candidate".into()); continue; }
                let attribution = fields.get("attribution").and_then(serde_json::Value::as_str).map(str::to_owned);
                let canonical = match CanonicalFactNormalizer::normalize(CanonicalFactInput {
                    candidate: &candidate, polarity, modality, attribution
                }) { Ok(value) => value, Err(reason) => { rejected.push(format!("canonical_{reason:?}")); continue; } };
                if result.len() >= maximum { return Err(FactExtractionError::NeedsSubdivision("shaped fact budget is saturated".into())); }
                result.push((candidate, canonical));
            }
        }
        Ok((result, rejected, missing))
    }
}
