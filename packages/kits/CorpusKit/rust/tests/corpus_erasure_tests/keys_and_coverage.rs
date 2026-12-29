// codechi:test rit
use super::*;

// ── V1, V2, V3 ──────────────────────────────────────────────────────────────

/// V1: the erasure key of "source-S" is the contract literal.
#[test]
fn v1_erasure_key_is_namespaced_digest_prefix() {
    assert_eq!(erasure_uuid(SOURCE_S, hlc(100, 0, 1)), Uuid::parse_str(V1_ERASURE_UUID).unwrap());
}

/// V2a: against erasure (100,0,1), chunks at or before it are stored scrubbed and chunks after
/// it keep their text. Equal stamps count as covered.
#[test]
fn v2_coverage_is_lexicographic_and_inclusive() {
    let b = Device::open("v2");
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(100, 0, 1)));

    let cases = [
        (hlc(99, 9, 9), true),
        (hlc(100, 0, 1), true),
        (hlc(100, 0, 2), false),
        (hlc(100, 1, 0), false),
        (hlc(101, 0, 0), false),
    ];
    for (stamp, covered) in cases {
        let row = c_origin_chunk(SOURCE_S, "vector two chunk text", stamp);
        let id = row_id(&row);
        b.deliver_upsert("chunks", row);
        let stored = b.chunk_row(id).unwrap_or_else(|| panic!("chunk at {stamp:?} not stored"));
        if covered {
            assert_eq!(row_text(&stored), "", "chunk at {stamp:?} is covered and must be scrubbed");
            assert!(is_null(stored.get("content_hash")), "chunk at {stamp:?} is covered: content_hash must be NULL");
        } else {
            assert_eq!(row_text(&stored), "vector two chunk text", "chunk at {stamp:?} is after the erasure");
            assert_eq!(stored.get("content_hash"), Some(&TypedValue::Blob(vec![0x5A; 32])));
        }
    }
}

/// V3: writing a stamp for a held erasure stores the maximum, in either order.
/// No Swift twin by name: covered by `v3LowerIncomingStampKeepsHeld` and `v3HigherIncomingStampRaisesAndScrubsNewlyCovered`.
#[test]
fn v3_erasure_merge_keeps_the_maximum_stamp() {
    let b = Device::open("v3");
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(100, 0, 1)));
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(90, 5, 2)));
    assert_eq!(b.erasure_stamp(SOURCE_S), Some(hlc(100, 0, 1)), "an older incoming stamp must not lower the held one");
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(100, 1, 1)));
    assert_eq!(b.erasure_stamp(SOURCE_S), Some(hlc(100, 1, 1)), "a newer incoming stamp raises the held one");

    // Order-free: the same writes in the other order end on the same stamp.
    let c = Device::open("v3-reverse");
    c.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(100, 1, 1)));
    c.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(90, 5, 2)));
    c.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(100, 0, 1)));
    assert_eq!(c.erasure_stamp(SOURCE_S), Some(hlc(100, 1, 1)));
    assert_eq!(c.erasure_rows().len(), 3, "each distinct stamp remains an immutable fact");
    assert_eq!(b.erasure_rows().len(), 3);
    for fact in b.erasure_rows().iter().chain(c.erasure_rows().iter()) {
        assert_eq!(row_id(fact), erasure_uuid(SOURCE_S, row_stamp(fact)));
    }
}
