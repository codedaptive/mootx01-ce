// codechi:test rit
use super::*;

// ── S-250: one immutable erasure row per erasure, folded to the maximum ──────

/// S-250 item 1: each local erasure is its own row. Two expunges around a re-add leave two rows,
/// and the folded frontier is the maximum of them.
#[test]
fn s250_each_erasure_is_its_own_immutable_row() {
    let _guard = shared_lock();
    let a = Device::open("s250-rows");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("A expunges S again");

    let rows = a.erasure_rows(SOURCE_S);
    assert_eq!(rows.len(), 2, "each erasure is its own immutable row (S-250 item 1)");
    let stamps: Vec<HLC> = rows.iter().map(stamp_of).collect();
    assert_eq!(a.erasure_stamp(SOURCE_S), stamps.iter().copied().max(), "the folded frontier is the maximum row");
}

/// S-250 item 4: an inbound erasure under the source-only key is refused, because the key is not
/// v5(source, its own stamp).
#[test]
fn s250_inbound_refuses_the_legacy_per_source_key() {
    let receiver = Device::open("s250-refuse");
    let row = erasure_values(
        Uuid::parse_str(KEY_SOURCE_ONLY_S).expect("source-only key"),
        SOURCE_S,
        HLC::new(100, 0, 1),
    );
    let delivered = receiver.deliver("corpus_erasures", row);
    assert!(matches!(delivered, Err(StorageError::ConstraintViolation { .. })), "an erasure under the source-only key is refused: {delivered:?}");
    assert_eq!(receiver.erasure_stamp(SOURCE_S), None, "nothing is held after the refusal");
}

/// S-250 and S-255: each golden erasure key is accepted by the inbound seam at its own stamp,
/// and the stamp is held as sent.
#[test]
fn s250_inbound_accepts_the_fixture_keyed_erasure_rows() {
    let fixture = identity_fixture();
    for name in ["e1_source_s_100_0_1", "e2_source_s_later_physical"] {
        let vector = fixture_vector(&fixture, "erasure_vectors", name);
        let receiver = Device::open(name);
        let stamp = vector_stamp(vector);
        let row = erasure_values(vector_uuid(vector), vector_str(vector, "source_id"), stamp);
        let delivered = receiver.deliver("corpus_erasures", row);
        assert!(delivered.is_ok(), "{name}: the golden erasure key is accepted at its stamp: {delivered:?}");
        assert_eq!(receiver.erasure_stamp(SOURCE_S), Some(stamp), "{name}: the stamp is held as sent");
    }
}

/// S-249 items 1 and 2: with the golden erasure frontier held, a re-ingest of the golden text
/// derives the golden frontier-named chunk id (vectors c2 and c3).
#[test]
fn s249_frontier_identity_matches_the_golden_vectors() {
    let _guard = shared_lock();
    let fixture = identity_fixture();
    for (erasure, chunk) in [("e1_source_s_100_0_1", "c2_frontier_100_0_1"), ("e2_source_s_later_physical", "c3_same_text_later_frontier")] {
        let erasure_vector = fixture_vector(&fixture, "erasure_vectors", erasure);
        let chunk_vector = fixture_vector(&fixture, "chunk_vectors", chunk);
        let device = Device::open(chunk);
        let row = erasure_values(vector_uuid(erasure_vector), vector_str(erasure_vector, "source_id"), vector_stamp(erasure_vector));
        let delivered = device.deliver("corpus_erasures", row);
        assert!(delivered.is_ok(), "{chunk}: the golden frontier erasure is accepted: {delivered:?}");
        assert_eq!(vector_frontier(chunk_vector), vector_stamp(erasure_vector), "{chunk}: the vector's frontier is the erasure");

        let source = vector_str(chunk_vector, "source_id");
        device.corpus.ingest(vector_str(chunk_vector, "text"), source, T_REINGEST).expect("ingest the golden text");
        let live = device.texted_rows(source);
        assert_eq!(live.len(), 1, "{chunk}: one live row holds the golden text");
        assert_eq!(row_id(&live[0]), vector_uuid(chunk_vector), "{chunk}: the product derives the golden id");
    }
}

/// guard_: the golden no-frontier vector c1 matches the product's three-field identity.
/// No Swift twin by name: covered by `s249SourceWithNoErasureKeepsTheThreeFieldIdentity`.
#[test]
fn guard_fixture_no_frontier_vector_matches_the_product() {
    let _guard = shared_lock();
    let fixture = identity_fixture();
    let vector = fixture_vector(&fixture, "chunk_vectors", "c1_no_frontier_three_field");
    let device = Device::open("fixture-c1");
    let source = vector_str(vector, "source_id");
    device.corpus.ingest(vector_str(vector, "text"), source, T_INGEST).expect("ingest the golden text");

    let rows = device.chunk_rows(source);
    assert_eq!(rows.len(), 1, "one chunk for the unerased source");
    assert_eq!(row_id(&rows[0]), vector_uuid(vector), "the product derives the golden three-field id");
}
