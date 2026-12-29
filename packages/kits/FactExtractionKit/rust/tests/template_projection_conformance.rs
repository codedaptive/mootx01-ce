// codechi:test zit
//! Contract 2.0.0 conformance (C1 v2 shapes, C1b, C15 v2): the shared
//! `Tests/Conformance/template_projection_v2.json` vector pins how a filled v4
//! template becomes the stored searchable triple (the template's `projection`
//! block over its slots, then today's text normalisation) and the load-time
//! validation of a schema_version 2 library: schema version, shape, fixed and
//! slot maps, and the projection block. The library is the 40 templates-v4
//! templates beside the vector; the gold cases cover 39 of them, every template
//! but `pattern`, which the AI model lab added (lab commit e3bca4d) after the
//! gold cases were picked. Mirror of Swift
//! `TemplateProjectionConformanceTests`; both ports read the same file.
use fact_extraction_kit::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn conformance() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance")
}

fn vector() -> Value {
    serde_json::from_slice(&std::fs::read(conformance().join("template_projection_v2.json")).unwrap()).unwrap()
}

fn library(vector: &Value) -> FactTemplateLibrary {
    FactTemplateLibrary::load(
        &conformance().join(vector["templates_directory"].as_str().unwrap()),
        vector["library_digest"].as_str().unwrap().into(),
    )
    .unwrap()
}

fn payload(item: &Value, library: &FactTemplateLibrary) -> FactTemplatePayload {
    let template = item["template"].as_str().unwrap();
    let definition = &library.templates[template];
    FactTemplatePayload {
        template: template.into(),
        variant: None,
        parent: definition.parent.clone(),
        fields: serde_json::from_value::<BTreeMap<String, String>>(item["fields"].clone()).unwrap(),
        conversation_date: None,
        speaker: None,
        source_row_id: "vector".into(),
        library_digest: library.digest.clone(),
        bit: Some(definition.bit),
        confidence: None,
        finder_confidence: None,
    }
}

fn expected(item: &Value) -> (String, String, String) {
    let e = &item["expected"];
    (
        e["subject"].as_str().unwrap().into(),
        e["predicate"].as_str().unwrap().into(),
        e["object"].as_str().unwrap().into(),
    )
}

#[test]
fn every_case_projects_to_the_expected_triple() {
    let vector = vector();
    let library = library(&vector);
    assert_eq!(library.templates.len(), 40);
    let cases = vector["cases"].as_array().unwrap();
    let templates: std::collections::BTreeSet<_> = cases.iter().map(|c| c["template"].as_str().unwrap()).collect();
    // Every template but `pattern` has gold cases (see the module comment).
    let gold: std::collections::BTreeSet<_> = library.templates.keys().map(String::as_str).filter(|t| *t != "pattern").collect();
    assert_eq!(templates, gold);
    for item in cases {
        assert_eq!(template_projection(&payload(item, &library), &library), expected(item), "{}", item["name"]);
    }
}

#[test]
fn every_case_yields_a_canonical_value_of_the_predicates_shape() {
    let vector = vector();
    let library = library(&vector);
    for item in vector["cases"].as_array().unwrap() {
        let (_, predicate, object) = expected(item);
        let value = template_canonical(payload(item, &library), &library).unwrap_or_else(|| panic!("{}", item["name"]));
        assert_eq!(value.predicate_id, predicate, "{}", item["name"]);
        assert_eq!(value.normalized_value, object, "{}", item["name"]);
        assert_eq!(value.shape_id, FactShapeCatalog::shape_for_predicate(&predicate).unwrap().id, "{}", item["name"]);
    }
}

/// The vector's template files as JSON objects, keyed by template name.
fn template_objects(vector: &Value) -> BTreeMap<String, Value> {
    std::fs::read_dir(conformance().join(vector["templates_directory"].as_str().unwrap())).unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("json"))
        .map(|p| serde_json::from_slice::<Value>(&std::fs::read(p).unwrap()).unwrap())
        .map(|object| (object["template"].as_str().unwrap().to_string(), object))
        .collect()
}

/// `edit` applied to the templates: template name (or "*") -> keys to
/// replace, null removing the key.
fn edited(objects: &BTreeMap<String, Value>, edit: &Value) -> BTreeMap<String, Value> {
    let mut out = objects.clone();
    for (target, keys) in edit.as_object().unwrap() {
        let names: Vec<String> = if target == "*" { out.keys().cloned().collect() } else { vec![target.clone()] };
        for name in names {
            let map = out.get_mut(&name).unwrap().as_object_mut().unwrap();
            for (key, value) in keys.as_object().unwrap() {
                if value.is_null() { map.remove(key); } else { map.insert(key.clone(), value.clone()); }
            }
        }
    }
    out
}

fn refusal(refusal: &Value) -> FactTemplateLibraryError {
    let text = |key: &str| refusal[key].as_str().unwrap().to_string();
    match refusal["case"].as_str().unwrap() {
        "mixedSchemaVersions" => FactTemplateLibraryError::MixedSchemaVersions {
            versions: refusal["versions"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect() },
        "unsupportedSchemaVersion" => FactTemplateLibraryError::UnsupportedSchemaVersion {
            template: text("template"), version: refusal["version"].as_i64().unwrap() },
        "shapeFields" => FactTemplateLibraryError::ShapeFields { template: text("template") },
        "shapeRequired" => FactTemplateLibraryError::ShapeRequired { template: text("template") },
        "fixedField" => FactTemplateLibraryError::FixedField { template: text("template"), field: text("field") },
        "slotMap" => FactTemplateLibraryError::SlotMap { template: text("template"), slot: text("slot") },
        "projectionMissing" => FactTemplateLibraryError::ProjectionMissing { template: text("template") },
        "projectionField" => FactTemplateLibraryError::ProjectionField { template: text("template"), field: text("field") },
        "projectionPredicate" => FactTemplateLibraryError::ProjectionPredicate { template: text("template"), predicate: text("predicate") },
        "projectionGuarantee" => FactTemplateLibraryError::ProjectionGuarantee { template: text("template") },
        other => FactTemplateLibraryError::InvalidLibrary(other.into()),
    }
}

#[test]
fn library_validation_matches_vector() {
    let vector = vector();
    let objects = template_objects(&vector);
    for item in vector["library_cases"].as_array().unwrap() {
        let definitions = edited(&objects, &item["edit"]).into_values()
            .map(|object| serde_json::from_value::<FactTemplateDefinition>(object).unwrap())
            .collect();
        let result = FactTemplateLibrary::new(definitions, "vector".into());
        if item["error"].is_null() {
            assert!(result.is_ok(), "{}: {:?}", item["name"], result.err());
        } else {
            assert_eq!(result.err(), Some(refusal(&item["error"])), "{}", item["name"]);
        }
    }
}

/// The directory loader reads each file's schema version before decoding it,
/// so a library written for schema 1 is refused by name, not as undecodable,
/// and one directory holding two schemas is refused as mixed.
#[test]
fn directory_loader_refuses_another_schema_by_name() {
    let objects = template_objects(&vector());
    let v3_style = serde_json::json!({
        "schema_version": 1, "template": "age", "parent": "Demographics", "bit": 0,
        "fields": ["subject", "age"], "field_types": {"subject": "string", "age": "string"},
        "required_fields": ["subject", "age"], "variants": {},
        "projection": {"subject": ["subject"], "predicates": [{"predicate": "other_fact", "object": "age"}]}
    });
    let cases = [
        (vec![("age.json", v3_style.clone())],
         FactTemplateLibraryError::UnsupportedSchemaVersion { template: "age".into(), version: 1 }),
        (vec![("age.json", v3_style.clone()), ("issue.json", objects["issue"].clone())],
         FactTemplateLibraryError::MixedSchemaVersions { versions: vec![1, 2] }),
        // A negative version is refused by name too, as in the Swift port.
        (vec![("age.json", { let mut v = v3_style; v["schema_version"] = serde_json::json!(-1); v })],
         FactTemplateLibraryError::UnsupportedSchemaVersion { template: "age".into(), version: -1 }),
    ];
    for (index, (files, want)) in cases.into_iter().enumerate() {
        let directory = std::env::temp_dir().join(format!("template-schema-{}-{index}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        for (name, object) in files {
            std::fs::write(directory.join(name), serde_json::to_vec(&object).unwrap()).unwrap();
        }
        let result = FactTemplateLibrary::load(&directory, "d".into());
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(result.err(), Some(want));
    }
}

/// Every template is a factoid or a fact: 20 and 20, metric and configuration
/// factoids, routine and pattern facts, purchase's action fixed to "bought".
#[test]
fn library_is_twenty_factoids_and_twenty_facts() {
    let library = library(&vector());
    let factoids = library.templates.values().filter(|d| d.shape == FactTemplateShape::Factoid).count();
    assert_eq!((factoids, library.templates.len() - factoids), (20, 20));
    assert_eq!(library.templates["metric"].shape, FactTemplateShape::Factoid);
    assert_eq!(library.templates["configuration"].shape, FactTemplateShape::Factoid);
    assert_eq!(library.templates["routine"].shape, FactTemplateShape::Fact);
    assert_eq!(library.templates["pattern"].shape, FactTemplateShape::Fact);
    assert_eq!(library.templates["purchase"].fixed, [("action".to_string(), "bought".to_string())].into());
    assert_eq!(library.templates["purchase"].extras, ["price", "seller", "recipient"]);
}

#[test]
fn without_variants_keeps_the_projection() {
    let library = library(&vector());
    let flat = library.without_variants();
    for (name, definition) in &library.templates {
        assert_eq!(flat.templates[name].projection, definition.projection, "{name}");
    }
}

/// A payload from another library still projects against the one given (the
/// re-projection reads the installed library), but the storage guard refuses it.
#[test]
fn storage_guard_requires_the_payloads_library() {
    let vector = vector();
    let library = library(&vector);
    let item = vector["cases"].as_array().unwrap().iter().find(|c| c["template"] == "issue").unwrap();
    let own = payload(item, &library);
    let foreign = FactTemplatePayload { library_digest: "another-library".into(), ..own.clone() };
    let source: String = own.fields.values().cloned().collect::<Vec<_>>().join(" ");
    for (payload, admitted) in [(own, true), (foreign, false)] {
        let (subject, predicate, object) = template_projection(&payload, &library);
        assert_eq!(subject, expected(item).0);
        let value = template_canonical(payload, &library).unwrap();
        let candidate = FactCandidate {
            subject, predicate, object, evidence_quote: source.clone(), confidence: 0.5,
            assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![], source_attribution_proof: None,
        };
        assert_eq!(validate_template_candidate(&candidate, &value, &source, &library), admitted);
    }
}

/// A template missing from the library projects to nothing and has no canonical value.
#[test]
fn unknown_template_projects_to_nothing() {
    let library = library(&vector());
    let payload = FactTemplatePayload {
        template: "retired".into(), variant: None, parent: "P".into(),
        fields: [("subject".to_string(), "a".to_string()), ("value".to_string(), "b".to_string())].into(),
        conversation_date: None, speaker: None, source_row_id: "r".into(), library_digest: library.digest.clone(), bit: None,
        confidence: None, finder_confidence: None,
    };
    assert_eq!(template_projection(&payload, &library), (String::new(), String::new(), String::new()));
    assert!(template_canonical(payload, &library).is_none());
}
