// codechi:test rit
//! The stored drawer `content_fingerprint` bytes, pinned by the shared vector
//! `../Tests/Conformance/drawer_fingerprint_v1.json`. Both ports hash the estate
//! UUID and the lineage in the uppercase hyphenated form (the form Swift's
//! `uuidString` produces; `drawer_fingerprint::uuid_text` emits it), so a drawer
//! stored by either port carries the same fingerprint (LOCUSKIT_SPEC § 5 B-7c).
//! The cases carry hex letters in both UUIDs; a digits-only control shows the
//! bytes do not hinge on letters alone.
use locus_kit::drawer::Drawer;
use locus_kit::drawer_fingerprint::{uuid_text, EstateFingerprintFamilies};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
struct Vector { format: String, cases: Vec<Case> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    name: String,
    #[serde(rename = "estateUUID")]
    estate_uuid: String,
    seed_text: String,
    #[serde(rename = "lineageID")]
    lineage_id: String,
    adjective_bitmap: i64,
    operational_bitmap: i64,
    provenance: i64,
    udc_code: String,
    #[serde(rename = "wikidataQID")]
    wikidata_qid: Option<String>,
    event_time_ms: i64,
    fingerprint_hex: String,
}

fn vector() -> Vector {
    serde_json::from_str(include_str!("../../Tests/Conformance/drawer_fingerprint_v1.json")).expect("shared drawer fingerprint vector")
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

/// The drawer of one case: only the fields the fingerprint reads are set.
fn drawer(case: &Case) -> Drawer {
    let mut d = Drawer::new("conformance", "conformance", "parent", "conformance", case.event_time_ms, "m");
    d.event_time = case.event_time_ms;
    d.lineage_id = Uuid::parse_str(&case.lineage_id).unwrap_or_else(|_| panic!("{}: lineage", case.name));
    d.adjective_bitmap = case.adjective_bitmap;
    d.operational_bitmap = case.operational_bitmap;
    d.provenance = case.provenance;
    d.udc_code = case.udc_code.clone();
    d.wikidata_qid = case.wikidata_qid.clone();
    d
}

#[test]
fn every_case_hashes_its_estate_uuid_uppercase_and_the_drawer_to_the_vector_bytes() {
    let vector = vector();
    assert_eq!(vector.format, "drawer-fingerprint-v1");
    assert_eq!(vector.cases.len(), 3);
    for case in &vector.cases {
        let estate = Uuid::parse_str(&case.estate_uuid).unwrap_or_else(|_| panic!("{}: estate", case.name));
        // The stores pass `uuid_text` (drawer store, access-field repair,
        // fingerprint refresh); seed_text pins its letter case.
        assert_eq!(uuid_text(&estate), case.seed_text, "{}: seed text", case.name);
        let families = EstateFingerprintFamilies::new(uuid_text(&estate));
        assert_eq!(hex(&families.fingerprint(&drawer(case)).wire_bytes()), case.fingerprint_hex, "{}", case.name);
    }
}

#[test]
fn hashing_the_lowercase_form_gives_other_bytes_so_the_vector_pins_the_letter_case() {
    for case in vector().cases.iter().filter(|c| c.seed_text != c.seed_text.to_lowercase()) {
        let families = EstateFingerprintFamilies::new(case.seed_text.to_lowercase());
        assert_ne!(hex(&families.fingerprint(&drawer(case)).wire_bytes()), case.fingerprint_hex, "{}", case.name);
    }
}
