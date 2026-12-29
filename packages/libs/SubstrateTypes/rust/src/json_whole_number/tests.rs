use super::*;
use serde_json::Value;

#[test]
fn conformance_vectors() {
    let fixture: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../Tests/Conformance/json_whole_number.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 50);
    for entry in cases {
        let label = entry["label"].as_str().unwrap();
        let text = entry["text"].as_str().unwrap();
        let bounds = &fixture["ranges"][entry["range"].as_str().unwrap()];
        let lo = bounds["min"].as_str().unwrap().parse::<i128>().unwrap();
        let hi = bounds["max"].as_str().unwrap().parse::<i128>().unwrap();
        let expected = match entry["expect"].as_str().unwrap() {
            "value" => Ok(entry["value"].as_str().unwrap().parse::<i128>().unwrap()),
            "malformed" => Err(JsonWholeNumberError::Malformed),
            "exponentTooLarge" => Err(JsonWholeNumberError::ExponentTooLarge),
            "fraction" => Err(JsonWholeNumberError::Fraction),
            "outOfRange" => Err(JsonWholeNumberError::OutOfRange),
            other => panic!("{label}: unknown expectation {other}"),
        };
        assert_eq!(decode_json_whole_number(text.as_bytes(), lo..=hi), expected, "{label}");
    }
}
