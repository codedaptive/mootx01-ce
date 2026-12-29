// codechi:test zit
//! ADR-037 conformance: the shared `Tests/Conformance/template_bits_v1.json`
//! vector pins the taxonomy-v2 template-to-bit table, load-time bit validation
//! and the check against an estate's recorded bits. Mirror of Swift
//! `TemplateBitsConformanceTests`; both ports read the same file.
use fact_extraction_kit::*;
use serde_json::Value;
use std::collections::BTreeMap;

fn vector() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/template_bits_v1.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// A minimal valid definition carrying `bit`, built through the wire form so
/// the required `bit` key is exercised by the decoder.
fn definition(template: &str, bit: i64) -> FactTemplateDefinition {
    serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": template, "parent": "Test", "shape": "factoid", "bit": bit,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "slot_map": {}, "fixed": {}, "extras": [],
        // The minimal valid projection block: the factoid's subject, then
        // `other_fact` its value.
        "projection": {"subject": ["subject"], "predicates": [{"predicate": "other_fact", "object": "value"}]}
    }))
    .unwrap()
}

fn definitions(pairs: &Value) -> Vec<FactTemplateDefinition> {
    pairs.as_array().unwrap().iter()
        .map(|pair| definition(pair[0].as_str().unwrap(), pair[1].as_i64().unwrap()))
        .collect()
}

fn expected(refusal: &Value) -> FactTemplateLibraryError {
    let text = |key: &str| refusal[key].as_str().unwrap().to_string();
    let int = |key: &str| refusal[key].as_i64().unwrap();
    match refusal["case"].as_str().unwrap() {
        "invalidBit" => FactTemplateLibraryError::InvalidBit { template: text("template"), bit: int("bit") },
        "duplicateBit" => FactTemplateLibraryError::DuplicateBit {
            bit: int("bit"),
            templates: refusal["templates"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect(),
        },
        "reassignedBit" => FactTemplateLibraryError::ReassignedBit {
            template: text("template"), recorded_bit: int("recordedBit"), library_bit: int("libraryBit") },
        "bitHeldByAnotherTemplate" => FactTemplateLibraryError::BitHeldByAnotherTemplate {
            bit: int("bit"), recorded_template: text("recordedTemplate"), library_template: text("libraryTemplate") },
        other => FactTemplateLibraryError::InvalidLibrary(other.into()),
    }
}

#[test]
fn taxonomy_table_is_thirty_four_unique_bits_from_zero() {
    let v = vector();
    let table = v["templates"].as_array().unwrap();
    assert_eq!(table.len(), 34);
    let bits: Vec<i64> = table.iter().map(|e| e["bit"].as_i64().unwrap()).collect();
    assert_eq!(bits, (0..34).collect::<Vec<_>>());
    let library = FactTemplateLibrary::new(
        table.iter().map(|e| definition(e["template"].as_str().unwrap(), e["bit"].as_i64().unwrap())).collect(),
        "taxonomy-v2".into(),
    )
    .unwrap();
    let want: BTreeMap<String, i64> = table.iter()
        .map(|e| (e["template"].as_str().unwrap().to_string(), e["bit"].as_i64().unwrap())).collect();
    assert_eq!(library.template_bits(), want);
}

#[test]
fn library_bit_validation_matches_vector() {
    for item in vector()["library_cases"].as_array().unwrap() {
        let defs = definitions(&item["definitions"]);
        let count = defs.len();
        let result = FactTemplateLibrary::new(defs, "vector".into());
        if item["error"].is_null() {
            assert_eq!(result.unwrap().template_bits().len(), count, "{}", item["name"]);
        } else {
            assert_eq!(result.unwrap_err(), expected(&item["error"]), "{}", item["name"]);
        }
    }
}

#[test]
fn recorded_bit_check_matches_vector() {
    for item in vector()["recorded_cases"].as_array().unwrap() {
        let library = FactTemplateLibrary::new(definitions(&item["library"]), "vector".into()).unwrap();
        let recorded: BTreeMap<String, i64> = item["recorded"].as_object().unwrap().iter()
            .map(|(k, v)| (k.clone(), v.as_i64().unwrap())).collect();
        let result = library.validate_recorded_bits(&recorded);
        if item["error"].is_null() {
            assert!(result.is_ok(), "{}: {result:?}", item["name"]);
        } else {
            assert_eq!(result.unwrap_err(), expected(&item["error"]), "{}", item["name"]);
        }
    }
}

#[test]
fn definition_without_bit_refuses_the_library_directory() {
    let directory = std::env::temp_dir().join(format!("template-bits-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("age.json"), serde_json::to_vec(&serde_json::json!({
        "schema_version": 2, "template": "age", "parent": "Test", "shape": "factoid",
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "slot_map": {}, "fixed": {}, "extras": [],
        "projection": {"subject": ["subject"], "predicates": [{"predicate": "other_fact", "object": "value"}]}
    })).unwrap()).unwrap();
    let result = FactTemplateLibrary::load(&directory, "d".into());
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(matches!(result, Err(FactTemplateLibraryError::InvalidLibrary(_))));
}

#[test]
fn payload_bit_round_trips_and_omits_absent_key() {
    let payload = |bit: Option<i64>| FactTemplatePayload {
        template: "age".into(), variant: None, parent: "Test".into(),
        fields: [("subject".to_string(), "Ann".to_string())].into(), conversation_date: None,
        speaker: None, source_row_id: "r#0".into(), library_digest: "d".into(), bit,
        confidence: None, finder_confidence: None,
    };
    let with = serde_json::to_value(payload(Some(0))).unwrap();
    assert_eq!(with["bit"], 0);
    assert_eq!(serde_json::from_value::<FactTemplatePayload>(with).unwrap().bit, Some(0));
    let legacy = serde_json::to_value(payload(None)).unwrap();
    assert!(legacy.get("bit").is_none());
    assert_eq!(serde_json::from_value::<FactTemplatePayload>(legacy).unwrap().bit, None);
}

#[test]
fn storage_guard_rejects_an_out_of_range_bit() {
    let source = "Ann works at Acme.";
    let library = FactTemplateLibrary::new(vec![serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "fixed": {}, "extras": [],
        "slot_map": {"subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]},
        "projection": {"subject": ["subject"], "predicates": [
            {"predicate": "works_at", "object": "qualifier"}, {"predicate": "has_role", "object": "value"}]}
    })).unwrap()], "d".into()).unwrap();
    for (bit, admitted) in [(9, true), (63, false), (-1, false)] {
        let payload = FactTemplatePayload {
            template: "occupation".into(), variant: None, parent: "Routine Activities".into(),
            fields: [("subject".to_string(), "Ann".to_string()), ("value".to_string(), "Acme".to_string()),
                ("qualifier".to_string(), "Acme".to_string())].into(),
            conversation_date: None, speaker: None, source_row_id: "r#0".into(), library_digest: "d".into(),
            bit: Some(bit), confidence: None, finder_confidence: None,
        };
        let value = template_canonical(payload.clone(), &library).unwrap();
        let (subject, predicate, object) = template_projection(&payload, &library);
        let candidate = FactCandidate {
            subject, predicate, object, evidence_quote: source.into(), confidence: 0.5,
            assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![], source_attribution_proof: None,
        };
        assert_eq!(validate_template_candidate(&candidate, &value, source, &library), admitted, "bit {bit}");
    }
}
