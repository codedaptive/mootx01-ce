// codechi:test zit
//! Mirror of Swift `FactTemplateLibraryErrorTextConformanceTests`;
//! both ports read the same error text vectors.
use fact_extraction_kit::FactTemplateLibraryError;
use serde_json::Value;
use std::collections::BTreeSet;

fn vector() -> Vec<Value> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/template_library_error_text_v1.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn description_matches_shared_vectors() {
    use FactTemplateLibraryError as Error;
    for row in vector() {
        let text = |key: &str| row[key].as_str().unwrap().to_owned();
        let int = |key: &str| row[key].as_i64().unwrap();
        let error = match row["case"].as_str().unwrap() {
            "invalidLibrary" => Error::InvalidLibrary(text("message")),
            "mixedSchemaVersions" => Error::MixedSchemaVersions {
                versions: row["versions"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect(),
            },
            "unsupportedSchemaVersion" => Error::UnsupportedSchemaVersion { template: text("template"), version: int("version") },
            "shapeFields" => Error::ShapeFields { template: text("template") },
            "shapeRequired" => Error::ShapeRequired { template: text("template") },
            "fixedField" => Error::FixedField { template: text("template"), field: text("field") },
            "slotMap" => Error::SlotMap { template: text("template"), slot: text("slot") },
            "invalidBit" => Error::InvalidBit { template: text("template"), bit: int("bit") },
            "duplicateBit" => Error::DuplicateBit {
                bit: int("bit"), templates: row["templates"].as_array().unwrap().iter()
                    .map(|v| v.as_str().unwrap().to_owned()).collect(),
            },
            "reassignedBit" => Error::ReassignedBit {
                template: text("template"), recorded_bit: int("recorded_bit"), library_bit: int("library_bit"),
            },
            "bitHeldByAnotherTemplate" => Error::BitHeldByAnotherTemplate {
                bit: int("bit"), recorded_template: text("recorded_template"), library_template: text("library_template"),
            },
            "projectionMissing" => Error::ProjectionMissing { template: text("template") },
            "projectionField" => Error::ProjectionField { template: text("template"), field: text("field") },
            "projectionPredicate" => Error::ProjectionPredicate { template: text("template"), predicate: text("predicate") },
            "projectionGuarantee" => Error::ProjectionGuarantee { template: text("template") },
            other => panic!("unknown case: {other}"),
        };
        assert_eq!(format!("{}", error), text("text"), "row: {row}");
    }
}

#[test]
fn shared_vector_coverage() {
    let rows = vector();
    let cases: BTreeSet<_> = rows.iter().map(|row| row["case"].as_str().unwrap()).collect();
    assert_eq!(cases, BTreeSet::from([
        "invalidLibrary", "mixedSchemaVersions", "unsupportedSchemaVersion", "shapeFields", "shapeRequired",
        "fixedField", "slotMap", "invalidBit", "duplicateBit", "reassignedBit", "bitHeldByAnotherTemplate",
        "projectionMissing", "projectionField", "projectionPredicate", "projectionGuarantee",
    ]));
}
