// codechi:test zit
use super::*;

// ── S249: the frontier-named chunk derivation, against the shared golden vectors ──

/// S-250 erasure key (`erasure_uuid(source_id, stamp)`): every shared
/// `erasure_vectors` case, including the packed boundary stamps e6 and e7, derives the exact UUID the
/// fixture pins for its own source and stamp. The key is a function of the stamp, not of the source
/// alone. Only the pinned literal is compared.
#[test]
fn s250_erasure_uuid_with_stamp_matches_every_shared_literal() {
    let fixture = identity_fixture();
    let vectors = fixture["erasure_vectors"].as_array().expect("erasure_vectors is an array");
    assert!(!vectors.is_empty(), "the fixture carries erasure vectors");
    for vector in vectors {
        let name = vector_str(vector, "name");
        let derived = erasure_uuid(vector_str(vector, "source_id"), vector_stamp(vector));
        let expected = Uuid::parse_str(vector_str(vector, "expected_uuid")).expect("expected_uuid parses");
        assert_eq!(derived, expected, "{name}: the erasure key is the shared literal at its own stamp");
    }
}

/// S-249 frontier derivation: every shared `chunk_vectors` case, including the
/// nonzero offset and the non-ASCII texts, derives through `Chunk::derive_id_with_erasure_frontier`
/// the exact UUID the fixture pins. The case's frontier is the optional erasure frontier. Only the
/// pinned literal is compared; this port does not recompute the derivation.
#[test]
fn s249_chunk_vectors_derive_with_the_erasure_frontier_to_the_shared_literals() {
    let fixture = identity_fixture();
    let vectors = fixture["chunk_vectors"].as_array().expect("chunk_vectors is an array");
    assert!(!vectors.is_empty(), "the fixture carries chunk vectors");
    for vector in vectors {
        let name = vector_str(vector, "name");
        let start_offset = usize::try_from(vector_int(vector, "start_offset")).expect("start_offset is a usize");
        let derived = Chunk::derive_id_with_erasure_frontier(
            vector_str(vector, "source_id"),
            start_offset,
            vector_str(vector, "text"),
            vector_frontier_opt(vector),
        );
        let expected = Uuid::parse_str(vector_str(vector, "expected_uuid")).expect("expected_uuid parses");
        assert_eq!(derived, expected, "{name}: the frontier derivation matches the shared literal");
    }
}
