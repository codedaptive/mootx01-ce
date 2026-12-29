// codechi:test rit
//! The re-grade event id matches the cross-port vector.
//!
//! The re-grade event: verb, id and refusal

use std::collections::BTreeMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use uuid::Uuid;

use super::support::{
    ACTIVE, NOW, REGRADED, VECTOR_ESTATE, bits, fact_triple, fixture, regrade_events, row,
    source_anchor, with,
};

/// The re-grade event id matches the cross-port vector. The vector is the
/// content id over fixed wire fields: estate (16 bytes, big-endian), row (16,
/// big-endian), HLC wire bytes (16, little-endian), the verb `regradeFromSource`
/// and a 0 byte, the after triple (three u64, big-endian), then the udc and qid
/// pointers (u64, big-endian). That is 106 bytes; the id is the first 16 bytes
/// of their SHA-256, read as a big-endian u128. On fixed writer inputs the
/// shipping writer (`apply`) stores the pinned bitmaps and issues the pinned
/// writer id. The Swift twin (`regradeEventIdMatchesTheCrossPortVector`) pins the
/// same two hex ids on the same inputs, so both ports issue the same event id.
#[test]
fn regrade_event_id_matches_the_cross_port_vector() {
    use locus_kit::fact_source_regrade::{apply, regraded, Outcome};
    use substrate_lib::audit_gate::content_id;
    use substrate_lib::verbs::{LatticeAnchor as Anchor, RowId};
    let estate = Uuid::parse_str(VECTOR_ESTATE).unwrap();

    // The content id of the fixed inputs.
    let row_key = RowId(Uuid::parse_str(ACTIVE).unwrap().as_u128());
    let hlc = substrate_types::hlc::HLC::new(1_790_000_000_000, 1, 7);
    let anchor = Anchor::new(0x0102030405060708, 0x1112131415161718);
    assert_eq!(content_id(estate.as_u128(), row_key, &hlc, "regradeFromSource", (2048, 0, 7), anchor),
        0xd1493ef62723cf87fca6b5931ea7b9de, "the pinned vector");

    // The writer on the fixture's facts: each event carries the content id of
    // its own fields. The source tightens to restricted, and the clock is a
    // counter, so the ids follow from the estate and the inputs.
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let tightened = with(source, Some(AdjectiveSensitivity::Restricted.raw_value()), None, None);
    let mut tick: i32 = 0;
    f.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(tightened))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone())))?;
        let mut stamp = || {
            tick += 1;
            Ok(substrate_types::hlc::HLC::new(1_790_000_000_000, tick, 7))
        };
        apply(&f.source.id, Some(source), txn.row_store().as_ref(), txn.audit_log().as_ref(), estate, "test", regraded,
            false, &mut stamp)?;
        Ok(())
    }).unwrap();
    let anchor = source_anchor(&row(&f.storage, "drawers", &f.source.id));
    for id in REGRADED {
        let regrade = regrade_events(&f, id);
        assert_eq!(regrade.len(), 1, "{id}: one regrade event");
        let event = &regrade[0];
        assert_eq!(event.estate_uuid, estate.as_u128(), "{id}: the vector's estate");
        assert_eq!(event.event_id, content_id(event.estate_uuid, event.row_id, &event.hlc, "regradeFromSource",
            event.after_bitmaps, anchor), "{id}: the writer's id is the content id of its own fields");
    }

    // The writer on fixed inputs, the Swift twin's: fact "fact-r279" filed with
    // adjective 0 and operational 0 under a captured source (udc "004"), the
    // source's adjective set to raw 2048 (restricted) in the transaction, no
    // prior source, the default merge, and a fixed stamp.
    let pinned_estate = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
    // `now` 2026-10-24T00:00:00Z in epoch milliseconds, logical count 0, node 1.
    let pinned_hlc = substrate_types::hlc::HLC::new(1_792_800_000_000, 0, 1);
    let pinned_anchor = Anchor::udc_qid("004", "");
    let pinned_row = RowId(row_key_derivation::deterministic_row_key("fact-r279").as_u128());
    // The fact is filed with no floor (operational 0): the insert masks bits
    // 17-36, so a floor cannot be planted. No field of the fact is stricter than
    // its restricted source, so the write records the laxest floor: bit 17
    // (recorded), bit 29 (the floor's exportability raw 32, public, so no field
    // is floored) and bit 36 (per field).
    let recorded_floor: i64 = (1 << 17) | (1 << 29) | (1 << 36);
    // The content id of these inputs with the after triple (adjective raw 2048,
    // operational `recorded_floor`, provenance 0); the Swift twin pins the same.
    let pinned: u128 = 0xa84ae752b99bf7d9a1b058dc597a829a;
    assert_eq!(content_id(pinned_estate.as_u128(), pinned_row, &pinned_hlc, "regradeFromSource", (2048, recorded_floor, 0),
        pinned_anchor), pinned, "the pinned writer vector");
    let vector_source = f.estate.capture(CaptureFrame::new("Vector source.", CaptureChannel::Typed, "regrade",
        LatticeAnchor::udc("004"), "test-agent", "minilm-v6"), NOW).unwrap();
    let mut fact = KGFact::new("fact-r279".into(), "s".into(), "p".into(), "o".into(), vector_source.id.clone(), NOW);
    fact.adjective_bitmap = 0;
    fact.operational_bitmap = 0;
    f.estate.add_kg_fact(&fact).unwrap();
    let mut outcome = Outcome::default();
    f.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(2048))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(vector_source.id.clone())))?;
        outcome = apply(&vector_source.id, None, txn.row_store().as_ref(), txn.audit_log().as_ref(), pinned_estate, "test",
            regraded, false, &mut || Ok(pinned_hlc))?;
        Ok(())
    }).unwrap();
    assert_eq!(outcome, Outcome { regraded: 1, demoted: 0, held_up: 0 });
    let stored = row(&f.storage, "kg_facts", "fact-r279");
    assert_eq!(fact_triple(&stored), (2048, recorded_floor, 0), "the stored row");
    let regrade = regrade_events(&f, "fact-r279");
    assert_eq!(regrade.len(), 1, "one re-grade event for the fact");
    let event = &regrade[0];
    assert_eq!(event.estate_uuid, pinned_estate.as_u128());
    assert_eq!(event.hlc, pinned_hlc);
    assert_eq!(event.row_id, pinned_row);
    assert_eq!(event.before_bitmaps, Some((0, 0, 0)));
    assert_eq!(event.after_bitmaps, (2048, recorded_floor, 0));
    assert_eq!(event.before_lattice_anchor, Some(pinned_anchor));
    assert_eq!(event.after_lattice_anchor, pinned_anchor);
    assert_eq!(event.event_id, pinned, "the gate-issued id is the vector's");
}
