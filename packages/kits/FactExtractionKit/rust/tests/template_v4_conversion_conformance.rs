// codechi:test zit
//! Contract 2.0.0 C1b conformance: the shared
//! `Tests/Conformance/template_v4_conversion_v1.json` vector pins how
//! `mootx01 upgrade` converts a stored payload whose fields are v3 names into
//! v4 fields (`FactTemplateDefinition::converted_fields`), equal to the model
//! lab's reference implementation (`shared/common/shapes.py` `to_v4`) over gold
//! labels, and that a payload already in v4 fields is left as it is. Mirror of Swift
//! `TemplateV4ConversionConformanceTests`; both ports read the same file.
use fact_extraction_kit::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn conformance() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance")
}

fn vector() -> Value {
    serde_json::from_slice(&std::fs::read(conformance().join("template_v4_conversion_v1.json")).unwrap()).unwrap()
}

fn library(vector: &Value) -> FactTemplateLibrary {
    FactTemplateLibrary::load(
        &conformance().join(vector["templates_directory"].as_str().unwrap()),
        vector["library_digest"].as_str().unwrap().into(),
    )
    .unwrap()
}

fn fields(value: &Value) -> BTreeMap<String, String> {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn every_case_converts_as_shapes_to_v4() {
    let vector = vector();
    let library = library(&vector);
    let cases = vector["cases"].as_array().unwrap();
    let converted: BTreeSet<_> =
        cases.iter().filter(|c| c["kind"] == "convert").map(|c| c["template"].as_str().unwrap()).collect();
    assert_eq!(converted.len(), 39);
    for item in cases {
        let definition = &library.templates[item["template"].as_str().unwrap()];
        let result = definition.converted_fields(&fields(&item["fields"]));
        if item["kind"] == "convert" {
            assert_eq!(result, Some(fields(&item["expected"])), "{}", item["name"]);
        } else {
            assert_eq!(result, None, "{}", item["name"]);
            assert_eq!(fields(&item["fields"]), fields(&item["expected"]), "{}", item["name"]);
        }
    }
}

/// Conversion is not repeated: a converted payload's keys are all fields of
/// its template, so converting it again is a no-op (`None`).
#[test]
fn a_converted_payload_is_not_converted_again() {
    let vector = vector();
    let library = library(&vector);
    for item in vector["cases"].as_array().unwrap().iter().filter(|c| c["kind"] == "convert") {
        let definition = &library.templates[item["template"].as_str().unwrap()];
        assert_eq!(definition.converted_fields(&fields(&item["expected"])), None, "{}", item["name"]);
    }
}
