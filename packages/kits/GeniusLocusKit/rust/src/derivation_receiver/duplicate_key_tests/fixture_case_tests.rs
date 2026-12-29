// codechi:test zit
//! The shared duplicate-key fixture's cases through the entry point and the bare decodes.

use super::*;

#[test]
fn every_refused_case_is_refused() {
    let refused = cases("refused");
    assert_eq!(refused.len(), 40);
    for c in &refused {
        let name = &c.name;
        match c.rule.as_str() {
            // serde_json refuses the text itself.
            "text" => assert!(serde_json::from_slice::<serde_json::Value>(&c.bytes).is_err(), "{name}"),
            // A `Value` read refuses a bad escape, but a typed decode skips
            // one in a value the type does not name (see
            // `the_bare_decodes_read_what_the_check_refuses`), so the check
            // refuses it in every document.
            "escape" => {
                assert!(serde_json::from_slice::<serde_json::Value>(&c.bytes).is_err(), "{name}");
                assert!(received_json::check(&c.bytes, document(&c.artifact_id)).is_err(), "{name}");
            }
            // serde_json refuses a leading zero itself; the check refuses
            // it too.
            _ if name == "factIntegerLeadingZero" => {
                assert!(serde_json::from_slice::<serde_json::Value>(&c.bytes).is_err(), "{name}");
                assert!(received_json::check(&c.bytes, document(&c.artifact_id)).is_err(), "{name}");
            }
            // serde_json alone reads the case as a `Value` (the fact read),
            // so the refusal comes from the entry point's check.
            _ => {
                assert!(serde_json::from_slice::<serde_json::Value>(&c.bytes).is_ok(), "{name}");
                assert!(received_json::check(&c.bytes, document(&c.artifact_id)).is_err(), "{name}");
            }
        }
        assert!(receive(c).is_err(), "{name}");
        if c.artifact_id == "facts-v1" { assert!(!valid(&c.bytes), "{name}"); }
    }
    assert_eq!(refused.iter().filter(|c| c.artifact_id == "facts-v1").count(), 26);
    let rules: BTreeSet<&str> = refused.iter().map(|c| c.rule.as_str()).collect();
    assert_eq!(rules, BTreeSet::from(["duplicate", "dictionaryKey", "text", "confusableKey", "integer", "escape", "identifier",
        "kind"]));
}

/// What the rules refuse, shown on the bare decodes. A typed decode here
/// ignores a Kelvin-sign `workKey` key and reads the ASCII one. A `Value`
/// fact read takes a float integer as
/// no integer, so `received_kg_facts` would store 0, and a typed decode
/// skips an unpaired surrogate in a key the type does not name.
#[test]
fn the_bare_decodes_read_what_the_check_refuses() {
    let refused = cases("refused");
    let case = |name: &str| refused.iter().find(|c| c.name == name).unwrap().bytes.clone();
    let kelvin: DerivationResult = serde_json::from_slice(&case("kelvinWorkKey")).unwrap();
    assert_eq!(kelvin.work_key.task_id, "fact-extraction");
    let fraction: Vec<serde_json::Value> = serde_json::from_slice(&case("factIntegerFraction")).unwrap();
    assert_eq!(fraction[0]["operationalBitmap"].as_i64(), None);
    let exponent: Vec<serde_json::Value> = serde_json::from_slice(&case("factIntegerExponent")).unwrap();
    assert_eq!(exponent[0]["templateBitmap"].as_i64(), None);
    // Out of range or `-0`: a `Value` read takes it as no integer.
    let above: Vec<serde_json::Value> = serde_json::from_slice(&case("factIntegerAboveInt64")).unwrap();
    assert_eq!(above[0]["templateBitmap"].as_i64(), None);
    let zero: Vec<serde_json::Value> = serde_json::from_slice(&case("factIntegerNegativeZero")).unwrap();
    assert_eq!(zero[0]["adjectiveBitmap"].as_i64(), None);
    // A typed i64 refuses an exponent already.
    assert!(serde_json::from_slice::<DerivationResult>(&case("envelopeIntegerExponent")).is_err());
    assert!(serde_json::from_slice::<DerivationResult>(&case("loneSurrogateInUnnamedValue")).is_ok());
    // Both ids read; the bytes tell them apart, since a Kelvin sign and `K`
    // are distinct.
    let id: Vec<serde_json::Value> = serde_json::from_slice(&case("nonASCIIFactId")).unwrap();
    assert_eq!(id[0]["id"].as_str(), Some("2s21c-fact-\u{212a}"));
    assert_ne!("\u{212a}", "K");
    // A `Value` fact read takes a non-string text field as no text
    // ("" in `received_kg_facts`) and a non-number `filedAt` as no number
    // (0), which the receive check refuses instead.
    let subject: Vec<serde_json::Value> = serde_json::from_slice(&case("factSubjectNumber")).unwrap();
    assert_eq!(fact_string(&subject[0], "subject"), None);
    let filed: Vec<serde_json::Value> = serde_json::from_slice(&case("factFiledAtString")).unwrap();
    assert_eq!(filed[0]["filedAt"].as_f64(), None);
}

/// The kind rule at identifier and integer positions: a fact read from a
/// `Value` takes a non-string id as no id and a non-integer bitmap as 0,
/// where the receive check refuses both. Valid escapes, a 19-digit and
/// a negative integer, and non-ASCII text outside identifiers pass.
#[test]
fn identifier_and_integer_positions_hold_their_kind() {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json")).unwrap();
    let base = f["baseArtifact"].as_str().unwrap();
    let with = |old: &str, new: &str| { assert_eq!(base.matches(old).count(), 1, "{old}"); base.replacen(old, new, 1) };
    let id = "\"id\":\"2s21c-fact\"";
    let bitmap = "\"operationalBitmap\":0";
    for refused in [with(id, "\"id\":5"), with(id, "\"id\":null"), with(id, "\"id\":{}"), with(id, "\"id\":[\"a\"]"),
        with(bitmap, "\"operationalBitmap\":\"0\""), with(bitmap, "\"operationalBitmap\":true"),
        with(bitmap, "\"operationalBitmap\":null"), with(bitmap, "\"operationalBitmap\":-0.0"),
        with(bitmap, "\"operationalBitmap\":0E0"), with(bitmap, "\"operationalBitmap\":[0]")] {
        assert!(serde_json::from_str::<Vec<serde_json::Value>>(&refused).is_ok(), "{refused}");
        assert!(received_json::check(refused.as_bytes(), Document::Facts).is_err(), "{refused}");
        assert!(received_kg_facts(&BTreeMap::from([("facts-v1".to_string(), refused.into_bytes())])).is_err());
    }
    // Before the check, a non-string id read as no id.
    let numeric: Vec<serde_json::Value> = serde_json::from_str(&with(id, "\"id\":5")).unwrap();
    assert_eq!(fact_string(&numeric[0], "id"), None);
    // A number position takes any number literal form.
    let filed_at = "\"filedAt\":821692800.1229999";
    for accepted in [with(bitmap, "\"operationalBitmap\":-1"), with(bitmap, "\"operationalBitmap\":4611686018427387904"),
        with(filed_at, "\"filedAt\":8.216928e8"), with(filed_at, "\"filedAt\":-1"), with(filed_at, "\"filedAt\":0"),
        with("\"object\":\"Paris\"", "\"object\":\"Paris\",\"note\":\"\\uD83D\\uDE00 \\u00e9 \\n \\/ \\u212A \u{212a}\""),
        with("\"subject\":\"Ada\"", "\"subject\":\"Ada\",\"note\":\"\\\\q\"")] {
        assert!(received_json::check(accepted.as_bytes(), Document::Facts).is_ok(), "{accepted}");
        assert_eq!(received_kg_facts(&BTreeMap::from([("facts-v1".to_string(), accepted.into_bytes())])).map(|(f, _)| f.len()), Ok(1));
    }
}

/// The divergence the dictionary rule closes: a map here keeps two keys
/// that compare equal under canonical equivalence (precomposed and decomposed
/// é, K and the Kelvin sign). Shown on the bare decode of each `dictionaryKey` case.
#[test]
fn a_bare_decode_keeps_both_equivalent_keys() {
    let refused = cases("refused");
    let case = |name: &str| refused.iter().find(|c| c.name == name).unwrap().bytes.clone();
    let canonical: ReceivedCanonicalFacts = serde_json::from_slice(&case("canonicalValuesNormalization")).unwrap();
    assert_eq!(canonical.canonical_values.len(), 2);
    let kelvin: ReceivedCanonicalFacts = serde_json::from_slice(&case("templateFieldsKelvin")).unwrap();
    assert_eq!(kelvin.canonical_values.values().next().unwrap().template_payload.as_ref().unwrap().fields.len(), 2);
    let envelope: DerivationResult = serde_json::from_slice(&case("coveredRangesByShapeNonASCII")).unwrap();
    assert_eq!(envelope.coverage.covered_ranges_by_shape.len(), 2);
}

#[test]
fn every_control_is_accepted() {
    let accepted = cases("accepted");
    assert_eq!(accepted.len(), 13);
    for c in &accepted {
        let name = &c.name;
        assert!(received_json::check(&c.bytes, document(&c.artifact_id)).is_ok(), "{name}");
        assert_eq!(receive(c), Ok(1), "{name}");
        if c.artifact_id == "facts-v1" { assert!(valid(&c.bytes), "{name}"); }
    }
    assert_eq!(accepted.iter().filter(|c| c.artifact_id == "facts-v1").count(), 10);
    let wide = accepted.iter().find(|c| c.name == "int64Bitmap19Digits").unwrap();
    let (facts, _) = received_kg_facts(&BTreeMap::from([("facts-v1".to_string(), wide.bytes.clone())])).unwrap();
    assert_eq!(facts[0].template_bitmap, 1 << 62);
}
