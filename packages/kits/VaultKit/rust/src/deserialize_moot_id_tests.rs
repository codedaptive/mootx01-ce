// codechi:test zit
use crate::note_ir::NoteIR;
use crate::palace_payload_envelope::PalaceEnvelopePayload;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    json: String,
    expect: String,
    uuid: Option<String>,
}

#[derive(Deserialize)]
struct HelperField {
    #[serde(rename = "mootID", default, deserialize_with = "crate::deserialize_moot_id::deserialize_moot_id")]
    moot_id: Option<Uuid>,
}

fn vectors() -> Vec<Case> {
    serde_json::from_str::<Vectors>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/VaultKitTests/Fixtures/moot_id_decode.json"
    )))
    .unwrap()
    .cases
}

fn with_field(mut base: Value, case: &Case) -> Value {
    let field: Value = serde_json::from_str(&case.json).unwrap();
    base.as_object_mut().unwrap().extend(field.as_object().unwrap().clone());
    base
}

fn note_json(case: &Case) -> Value {
    with_field(json!({
        "stableSourceKey": "note", "body": [], "frontmatter": {},
        "links": [], "tags": [], "originalPath": ""
    }), case)
}

fn payload_json(case: &Case) -> Value {
    with_field(json!({
        "stableSourceKey": "note", "frontmatter": {}, "links": [], "tags": [],
        "originalPath": "", "facts": [], "pathComponents": [], "scope": {}, "kind": "note"
    }), case)
}

fn assert_result(case: &Case, result: Result<Option<Uuid>, serde_json::Error>) {
    match case.expect.as_str() {
        "decodes" => assert_eq!(
            result.unwrap_or_else(|err| panic!("{} should decode: {err}", case.name)),
            Some(Uuid::parse_str(case.uuid.as_deref().unwrap()).unwrap()),
            "{}", case.name
        ),
        "fails" => assert!(result.is_err(), "{} should fail decoding", case.name),
        "absent" => assert_eq!(
            result.unwrap_or_else(|err| panic!("{} should decode: {err}", case.name)),
            None,
            "{}", case.name
        ),
        other => panic!("unknown expectation: {other}"),
    }
}

fn check_types(name: &str) {
    let case = vectors().into_iter().find(|case| case.name == name).unwrap();
    assert_result(&case, serde_json::from_value::<NoteIR>(note_json(&case)).map(|note| note.moot_id));
    assert_result(&case, serde_json::from_value::<PalaceEnvelopePayload>(payload_json(&case)).map(|payload| payload.moot_id));
}

#[test]
fn hyphenated_lower_decodes() { check_types("hyphenated_lower"); }

#[test]
fn hyphenated_upper_decodes() { check_types("hyphenated_upper"); }

#[test]
fn simple_fails() { check_types("simple"); }

#[test]
fn braced_fails() { check_types("braced"); }

#[test]
fn urn_fails() { check_types("urn"); }

#[test]
fn absent_is_none() { check_types("absent"); }

#[test]
fn null_is_none() { check_types("null"); }

#[test]
fn helper_obeys_all_vectors() {
    for case in vectors() {
        let result = serde_json::from_str::<HelperField>(&case.json).map(|field| field.moot_id);
        assert_result(&case, result);
    }
}

#[test]
fn lowercase_reserializes_uppercase_in_both_types() {
    let case = vectors().into_iter().find(|case| case.name == "hyphenated_lower").unwrap();
    let note: NoteIR = serde_json::from_value(note_json(&case)).unwrap();
    let payload: PalaceEnvelopePayload = serde_json::from_value(payload_json(&case)).unwrap();
    assert_eq!(serde_json::to_value(note).unwrap()["mootID"], "E621E1F8-C36C-495A-93FC-0C247A3E6E5F");
    assert_eq!(serde_json::to_value(payload).unwrap()["mootID"], "E621E1F8-C36C-495A-93FC-0C247A3E6E5F");
}
