// codechi:test zit
//! The shared `Tests/Conformance/template_integer_fields_v1.json` vector pins
//! how a template's integer fields decode: an integral number written as `2.0`
//! or `4e0` is an integer (as Swift's `JSONDecoder` reads it), a non-integral
//! one or one outside the `i64` range refuses the library. Mirror of Swift
//! `TemplateIntegerFieldsConformanceTests`; both ports read the same file.
use fact_extraction_kit::*;
use serde_json::Value;

#[test]
fn integer_fields_decode_as_the_vector_says() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/template_integer_fields_v1.json");
    let vector: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let base = vector["template"].as_str().unwrap();
    let cases = vector["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let mut text = base.to_string();
        for pair in case["replace"].as_array().unwrap() {
            let (old, new) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
            assert!(text.contains(old), "{name}");
            text = text.replace(old, new);
        }
        let dir = std::env::temp_dir().join(format!("integer-fields-{}", std::process::id()) + name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("age.json"), &text).unwrap();
        let result = FactTemplateLibrary::load(&dir, "integer-fields".into());
        std::fs::remove_dir_all(&dir).unwrap();
        if let Some(expected) = case.get("expected") {
            let library = result.unwrap_or_else(|e| panic!("{name}: {e}"));
            let definition = &library.templates["age"];
            assert_eq!(Some(definition.schema_version), expected["schema_version"].as_i64(), "{name}");
            assert_eq!(Some(definition.bit), expected["bit"].as_i64(), "{name}");
        } else {
            let error = &case["error"];
            match (error["case"].as_str().unwrap(), result) {
                ("invalidLibrary", Err(FactTemplateLibraryError::InvalidLibrary(_))) => {}
                ("unsupportedSchemaVersion", Err(FactTemplateLibraryError::UnsupportedSchemaVersion { template, version })) => {
                    assert_eq!(Some(template.as_str()), error["template"].as_str(), "{name}");
                    assert_eq!(Some(version), error["version"].as_i64(), "{name}");
                }
                (expected, other) => panic!("{name}: expected {expected}, got {other:?}"),
            }
        }
    }
}
