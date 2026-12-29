// codechi:test rit
use super::*;

/// A negative physical time and a logical count above 16 bits are values the packed form cannot
/// hold, so only the InMemory estate can store them. Opening over both still continues after the
/// wide row: the negative row is dropped, the wide row is used as stored, and the first stamp at
/// its instant carries past the 16-bit field to the next millisecond. The shared seed-selection
/// vectors pin each rule alone.
#[test]
fn out_of_range_typed_rows_are_sanitised_when_seeding() {
    let _guard = shared_lock();
    let storage = open_in_memory_estate();
    file_chunks(&storage, &[
        seeded_chunk("negative", "Row with a negative physical time.", HLC::new(-5, 0, 1)),
        seeded_chunk("wide", "Row with a logical count past 16 bits.", HLC::new(1000, 70_000, 1)),
    ]);
    open_corpus(&storage).ingest("Probe after out-of-range rows.", "probe", 1000).unwrap();
    assert_eq!(stamps_by_source(&storage)["probe"], HLC::new(1001, 0, 1));
}

/// A typed row with logical count `i32::MAX` is the open-path case at the logical maximum. The seed
/// keeps the count as stored (no upper clamp), so the generator's next send carries to
/// (physical + 1, 0). The shared seed-selection case `true_top_row` pins the stored value.
#[test]
fn typed_row_with_int32_max_logical_seeds_unclamped_and_carries() {
    let _guard = shared_lock();
    let storage = open_in_memory_estate();
    file_chunks(&storage, &[
        seeded_chunk("int32-max", "Row with the largest typed logical count.", HLC::new(1000, i32::MAX, 1)),
    ]);
    open_corpus(&storage).ingest("Probe after the int32-max row.", "probe", 1000).unwrap();
    assert_eq!(
        stamps_by_source(&storage)["probe"],
        HLC::new(1001, 0, 1),
        "the generator's send must carry to (1001, 0)"
    );
}

/// A negative physical row never seeds the clock, even though its logical count (9) is above the
/// valid row's (3). Seed selection drops the row before it compares logical counts, so the probe
/// continues after the valid row alone. A selection that compared logical counts first would seed
/// from the negative row and stamp (1000, 0) instead.
#[test]
fn negative_typed_row_never_seeds_the_clock() {
    let _guard = shared_lock();
    let storage = open_in_memory_estate();
    file_chunks(&storage, &[
        seeded_chunk("negative", "Row with a negative physical time.", HLC::new(-5, 9, 1)),
        seeded_chunk("valid", "Row at a valid instant.", HLC::new(1000, 3, 1)),
    ]);
    open_corpus(&storage).ingest("Probe after the valid row.", "probe", 1000).unwrap();
    assert_eq!(
        stamps_by_source(&storage)["probe"],
        HLC::new(1000, 4, 1),
        "the seed must be the valid (1000, 3) row"
    );
}
