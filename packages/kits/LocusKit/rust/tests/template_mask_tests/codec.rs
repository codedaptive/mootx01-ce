// codechi:test zit
//! Template mask encode/decode against the shared vector, and the row codec's template bitmap.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::kg_fact::{KGFact, KGFactExtractionMetadata};
use serde_json::Value;

use super::support::*;

/// The vector lives beside the template library it pins, in FactExtractionKit;
/// LocusKit reads it for the mask encode/decode half.
fn vector() -> Value {
    serde_json::from_str(include_str!("../../../../FactExtractionKit/Tests/Conformance/template_bits_v1.json")).unwrap()
}

#[test]
fn mask_encode_and_decode_match_the_shared_vector() {
    let v = vector();
    for item in v["masks"].as_array().unwrap() {
        let bits: Vec<i64> = item["bits"].as_array().unwrap().iter().map(|b| b.as_i64().unwrap()).collect();
        let mask = item["mask"].as_i64().unwrap();
        assert_eq!(KGFact::template_bitmap_for_bits(&bits), Some(mask), "{bits:?}");
        let mut fact = KGFact::new("f".into(), "s".into(), "p".into(), "o".into(), String::new(), NOW);
        fact.template_bitmap = mask;
        let mut sorted = bits.clone();
        sorted.sort_unstable();
        assert_eq!(fact.template_bits(), sorted, "{mask}");
    }
    for bit in v["invalid_bits"].as_array().unwrap() {
        assert_eq!(KGFact::template_bitmap_for_bits(&[0, bit.as_i64().unwrap()]), None, "bit {bit}");
    }
    assert_eq!(KGFactExtractionMetadata::default().template_bitmap, 0);
}

#[test]
fn the_row_codec_stores_and_reads_template_bitmap() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let mut fact = KGFact::new(uuid::Uuid::new_v4().to_string(), "Ann".into(), "works_at".into(), "Acme".into(), String::new(), NOW);
    fact.template_bitmap = (1 << 9) | (1 << 62);
    store.add_kg_fact(&fact).unwrap();
    let loaded = store.get_kg_fact(&fact.id).unwrap().unwrap();
    assert_eq!(loaded.template_bitmap, fact.template_bitmap);
    assert_eq!(loaded.template_bits(), vec![9, 62]);
}
