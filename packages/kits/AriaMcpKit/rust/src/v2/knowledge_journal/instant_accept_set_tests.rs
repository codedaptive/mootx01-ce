// codechi:test rit
use super::rfc3339_millis;

/// The caller-instant accept set against the shared fixture
/// `Tests/Conformance/aria_v2_instant_accept_set.json`: every accepted
/// spelling lands on the fixture's epoch millisecond and every refused
/// spelling is refused.
#[test]
fn instant_accept_set_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../Tests/Conformance/aria_v2_instant_accept_set.json"
    ))
    .expect("instant fixture must parse");
    let accepted = fixture["accepted"].as_array().expect("accepted");
    let refused = fixture["refused"].as_array().expect("refused");
    assert!(accepted.len() >= 10 && refused.len() >= 30);
    for entry in accepted {
        let text = entry["text"].as_str().expect("text");
        let fraction = entry["fraction"].as_bool().expect("fraction");
        assert_eq!(rfc3339_millis(text, fraction), entry["millis"].as_i64(), "{text}");
    }
    for entry in refused {
        let text = entry["text"].as_str().expect("text");
        let fraction = entry["fraction"].as_bool().expect("fraction");
        assert_eq!(rfc3339_millis(text, fraction), None, "{}", entry["label"]);
    }
}

/// The Date-to-milliseconds rounding rule against the shared fixture
/// `libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json`:
/// every caller string parses to its exact millisecond, the same instant
/// as f64 seconds rounds back to it through `epoch_millis_from_secs`, and
/// every sub-millisecond instant rounds to the nearest millisecond. The
/// fixture's Rust truncation flags hold here, so a truncating narrowing
/// (`(secs * 1000.0) as i64`) would miss every flagged case.
#[test]
fn epoch_millis_rounding_fixture() {
    use substrate_types::epoch_millis::epoch_millis_from_secs;
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json"
    ))
    .expect("epoch-millis fixture must parse");
    let cases = fixture["cases"].as_array().expect("cases");
    let seconds_cases = fixture["secondsCases"].as_array().expect("secondsCases");
    assert!(cases.len() >= 50 && seconds_cases.len() >= 6);
    let mut flagged = 0;
    for entry in cases {
        let text = entry["text"].as_str().expect("text");
        let millis = entry["millis"].as_i64().expect("millis");
        assert_eq!(rfc3339_millis(text, true), Some(millis), "{text}");
        let secs = millis as f64 / 1000.0;
        assert_eq!(epoch_millis_from_secs(secs), millis, "{text}");
        let flag = entry["rustTruncationDiffers"].as_bool().expect("flag");
        assert_eq!((secs * 1000.0) as i64 != millis, flag, "{text} truncation flag");
        flagged += usize::from(flag);
    }
    for entry in seconds_cases {
        let secs = entry["seconds"].as_f64().expect("seconds");
        let millis = entry["millis"].as_i64().expect("millis");
        assert_eq!(epoch_millis_from_secs(secs), millis, "{}", entry["label"]);
        let flag = entry["rustTruncationDiffers"].as_bool().expect("flag");
        assert_eq!((secs * 1000.0) as i64 != millis, flag, "{} truncation flag", entry["label"]);
        flagged += usize::from(flag);
    }
    assert!(flagged >= 10, "fixture must discriminate in Rust: {flagged}");
}
