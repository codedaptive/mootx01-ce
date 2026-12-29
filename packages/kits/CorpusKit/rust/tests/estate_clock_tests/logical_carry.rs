// codechi:test rit
use super::*;

/// The public chunker, with one caller-owned generator, carries past the 16-bit logical field. A
/// fresh generator stamps (CARRY_INSTANT, 0) and (CARRY_INSTANT, 1); a generator seeded two stamps
/// below the field's top then crosses the carry. Both run through the public `chunk` and match
/// the canonical carry vector's values at the head and at the carry. The stamps strictly ascend in
/// HLC order and stay distinct in packed form.
#[test]
fn public_chunk_carries_logical_past_the_16_bit_packed_field() {
    let head = chunk_stamps(&mut HLCGenerator::new(1), 2, "head");
    assert_eq!(
        head,
        vec![HLC::new(CARRY_INSTANT, 0, 1), HLC::new(CARRY_INSTANT, 1, 1)],
        "the head of the sequence before the carry"
    );

    let boundary: Vec<HLC> = carry_boundary_chunks().iter().map(|stamped| stamped.hlc).collect();
    assert_eq!(boundary, expected_boundary_stamps(), "the stamps across the carry");

    assert!(
        boundary.iter().all(|hlc| hlc.logical_count <= 0xFFFF),
        "a logical count exceeds the 16-bit packed field"
    );
    for (index, pair) in boundary.windows(2).enumerate() {
        assert!(
            pair[0] < pair[1],
            "stamp {} ({:?}) does not follow stamp {} ({:?})",
            index + 1,
            pair[1],
            index,
            pair[0]
        );
    }
    let packed: HashSet<u64> = boundary.iter().map(|hlc| hlc.packed()).collect();
    assert_eq!(packed.len(), boundary.len(), "packed stamps collide across the carry");
}

/// The stamps either side of the carry, as the public chunker assigned them, persist through
/// BundleStore on SQLite unchanged and distinct. The test above checks the same four stamps in
/// memory. Four chunks hold the boundary: (1000, 65534), (1000, 65535), (1001, 0) and (1001, 1),
/// with node 1.
#[test]
fn stamps_either_side_of_the_carry_persist_distinct_through_bundle_store() {
    let _guard = shared_lock();

    let boundary = carry_boundary_chunks();
    assert_eq!(
        boundary.iter().map(|stamped| stamped.hlc).collect::<Vec<_>>(),
        expected_boundary_stamps(),
        "the chunker must assign the four stamps that straddle the carry"
    );

    let scratch = ScratchDir::new("carry-boundary");
    let storage = open_sqlite_estate(&scratch);
    file_chunks(&storage, &boundary);

    // The packed field holds 16 logical bits, so a persisted stamp at logical 65535 must read back
    // exactly as the chunker assigned it.
    let persisted = stamps_by_source(&storage);
    for stamped in &boundary {
        assert_eq!(
            persisted.get(&stamped.source_id).copied(),
            Some(stamped.hlc),
            "the stamp for {} changed on the way to SQLite",
            stamped.source_id
        );
    }
    assert_distinct_stamps(&storage, boundary.len(), "the carry boundary on SQLite");
}
