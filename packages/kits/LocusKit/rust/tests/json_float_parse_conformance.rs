// codechi:test zit
//! Every literal in the shared vector `../Tests/Conformance/json_float_parse_v1.json`
//! parses to the vector's binary64 bits through serde_json (built with
//! `float_roundtrip` in every workspace member) and through the canonical
//! payload decoder.
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row { literal: String, bits: String, serde_default_off: Option<bool> }

#[derive(Deserialize)]
struct Vector { format: String, rows: Vec<Row> }

fn vector() -> Vector {
    serde_json::from_str(include_str!("../../Tests/Conformance/json_float_parse_v1.json")).expect("shared float vector")
}

fn bits(row: &Row) -> u64 { u64::from_str_radix(&row.bits, 16).expect("hex bits") }

#[test]
fn every_literal_parses_to_the_vector_bits() {
    let vector = vector();
    assert_eq!(vector.format, "json-float-parse-v1");
    assert!(vector.rows.len() >= 20);
    assert!(vector.rows.iter().any(|r| r.literal == "0.48256706998837917" && r.serde_default_off == Some(true)));
    for row in &vector.rows {
        let typed: Vec<f64> = serde_json::from_str(&format!("[{}]", row.literal)).expect("parses");
        assert_eq!(typed[0].to_bits(), bits(row), "typed {}", row.literal);
        let tree: serde_json::Value = serde_json::from_str(&format!("[{}]", row.literal)).expect("parses");
        assert_eq!(tree[0].as_f64().map(f64::to_bits), Some(bits(row)), "Value {}", row.literal);
    }
}

/// Each in-range literal, as the template payload's finder confidence,
/// decodes to the vector bits (the case `template-confidences` of
/// `canonical_payload_v1.json` with its finder confidence replaced).
#[test]
fn every_in_range_literal_decodes_as_a_canonical_confidence() {
    let canonical: serde_json::Value =
        serde_json::from_str(include_str!("../../Tests/Conformance/canonical_payload_v1.json")).expect("canonical vector");
    let base = canonical["cases"].as_array().unwrap().iter()
        .find(|c| c["name"] == "template-confidences").unwrap()["payload"].as_str().unwrap().to_owned();
    let field = "\"finder_confidence\":0.48256706998837917";
    assert_eq!(base.matches(field).count(), 1);
    for row in &vector().rows {
        if !(0.0..=1.0).contains(&f64::from_bits(bits(row))) { continue; }
        let payload = base.replace(field, &format!("\"finder_confidence\":{}", row.literal));
        let value = FactCanonicalValueStore::decode_payload(payload.as_bytes()).unwrap_or_else(|| panic!("{}", row.literal));
        assert_eq!(value.template_payload.and_then(|p| p.finder_confidence).map(f64::to_bits), Some(bits(row)), "{}", row.literal);
    }
}
