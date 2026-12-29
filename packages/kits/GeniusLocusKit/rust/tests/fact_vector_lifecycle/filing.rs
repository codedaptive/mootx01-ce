// codechi:test rit
// Filing a fact: owed without an encoder and paid by the duty, paid inline
// with one, and returned as inserted with bit 14 clear.

use std::sync::Arc;

use locus_kit::kg_fact::KGFact;

use super::support::{fact_lane, file, provision, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

#[test]
fn filed_without_encoder_is_owed_then_paid_by_the_duty() {
    let (mut coord, h, store, _) = provision();
    assert!(coord.registered_span_encoder(&h).is_none());
    file(&coord, &h, "fact-owed", "alpha project", "the beta team");

    let owed = fact_lane(&coord, &h);
    assert_eq!((owed.pending, owed.in_flight), (1, 0));
    assert_eq!(owed.detail.as_deref(), Some("encoder not loaded"));
    assert!(rows(&store, "fact-owed", MODEL_ID).is_empty());
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 1);

    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    let encoder = StubEncoder::new();
    let paid = coord.run_span_encode_batch_with(&h, Some(&encoder), &store, 64, NOW).expect("duty batch");
    assert!(paid >= 1);

    assert_eq!(fact_lane(&coord, &h).pending, 0);
    let written = rows(&store, "fact-owed", MODEL_ID);
    assert_eq!(written.iter().map(|r| r.index).collect::<Vec<_>>(), vec![0, 1], "exactly two rows: subject half 0, body half 1");
    assert_eq!(
        written.iter().map(|r| r.int8.clone()).collect::<Vec<_>>(),
        vec![vec![127, 0, 0, 0], vec![0, 127, 0, 0]],
        "subject 'alpha project' and body 'is owned by the beta team', each one whole span"
    );
    assert_eq!(written.iter().map(|r| r.end_word).collect::<Vec<_>>(), vec![2, 6], "end word = word count of each half's text");
    assert!(
        written.iter().all(|r| r.start_word == 0 && r.content_version.is_empty()),
        "the content-version slot carries the source drawer id (unanchored: empty)"
    );
    assert!(stored_fact(&coord, &h, "fact-owed").is_fact_vectors_indexed());
}

#[test]
fn filed_with_encoder_is_paid_inline() {
    let (mut coord, h, store, _) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-inline", "alpha project", "the beta team");

    assert_eq!(rows(&store, "fact-inline", MODEL_ID).iter().map(|r| r.index).collect::<Vec<_>>(), vec![0, 1]);
    assert!(stored_fact(&coord, &h, "fact-inline").is_fact_vectors_indexed());
    let lane = fact_lane(&coord, &h);
    assert_eq!(lane.pending, 0);
    assert_eq!(lane.detail, Some(format!("model: {MODEL_ID}")));
}

#[test]
fn filing_returns_the_row_as_inserted_with_bit_14_clear() {
    let (mut coord, h, _, _) = provision();
    let extraction = locus_kit::kg_fact::KGFactExtractionMetadata {
        operational_bitmap: KGFact::FACT_VECTORS_INDEXED_FLAG | (1 << 13),
        ..locus_kit::kg_fact::KGFactExtractionMetadata::default()
    };
    let origin = locus_kit::kg_fact::KGFactOrigin::default();

    // No encoder: the caller's bit 14 reaches neither the returned value nor
    // the stored row.
    let returned = coord
        .add_kg_fact_with_id_origin_and_extraction(&h, "fact-owed-bits", "alpha", "is", "one", "", &origin, &extraction, NOW)
        .expect("file");
    assert_eq!(returned.operational_bitmap, 1 << 13, "caller input never sets bit 14");
    assert_eq!(stored_fact(&coord, &h, "fact-owed-bits").operational_bitmap, 1 << 13, "the stored row owes its vectors");

    // With an encoder: the returned value is still the row as inserted; the
    // store says the vectors exist.
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    let returned = coord
        .add_kg_fact_with_id_origin_and_extraction(&h, "fact-bits", "alpha", "is", "one", "", &origin, &extraction, NOW)
        .expect("file");
    assert_eq!(returned.operational_bitmap, 1 << 13, "caller input never sets bit 14");
    assert!(stored_fact(&coord, &h, "fact-bits").is_fact_vectors_indexed(), "the store says the vectors exist");
}
