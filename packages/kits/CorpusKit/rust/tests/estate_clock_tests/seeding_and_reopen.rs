// codechi:test rit
// Past 150 lines: five cases of one rule, a reopened estate seeds its clock from the stored stamps: a corrupt row, decoded order, the 2^40 ms boundary, a present-day instant, the largest stamp.
use super::*;

#[test]
fn corrupt_persisted_hlc_does_not_block_corpus_open() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("corrupt-hlc");
    let storage = open_sqlite_estate(&scratch);
    file_chunks(&storage, &[
        seeded_chunk("corrupt", "bad timestamp", HLC::new(100, 0, 1)),
        seeded_chunk("valid", "valid timestamp", HLC::new(200, 3, 1)),
    ]);
    let connection = persistence_kit::sqlite_open_v2(scratch.database(), rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open corruption connection");
    connection.execute("UPDATE chunks SET hlc = 'not-an-hlc' WHERE source_id = 'corrupt'", []).unwrap();
    let corpus = open_corpus(&storage);
    corpus.ingest("probe document", "probe", 200).unwrap();
    let chunks = BundleStore::open(storage).unwrap().chunks_for_source("probe", None).unwrap();
    assert_eq!(chunks[0].hlc, HLC::new(200, 4, 1));
}

/// A seed follows the decoded (physical, logical) order, not the packed order. The earlier row
/// carries logical 5, so it packs above the later row, and the later row is the greatest seed. A
/// probe ingested at the later instant takes logical 1 after that seed, giving (later, 1, node 1).
/// An earlier-row seed would give (later, 0), which equals the later row.
#[test]
fn seed_follows_chronological_order_when_packed_order_differs() {
    let _guard = shared_lock();

    let earlier = HLC::new(EARLIER_MILLIS, 5, 1);
    let later = HLC::new(LATER_MILLIS, 0, 1);
    // Fixture guard: if the two orders agree, the test cannot tell a packed-order seed from a
    // chronological one.
    assert!(
        earlier.packed() > later.packed(),
        "fixture: the earlier instant with logical 5 must pack above the later instant"
    );
    assert!(later > earlier, "fixture: the later instant must be chronologically greater");

    let scratch = ScratchDir::new("seed-order");
    let storage = open_sqlite_estate(&scratch);
    file_chunks(
        &storage,
        &[
            seeded_chunk("seed-earlier", "Seed document at the earlier instant.", earlier),
            seeded_chunk("seed-later", "Seed document at the later instant.", later),
        ],
    );

    let corpus = open_corpus(&storage);
    corpus
        .ingest("Probe document filed after the seed.", "doc-probe", LATER_MILLIS)
        .expect("probe ingest after the seed");

    let probe = persisted_stamps(&storage)
        .into_iter()
        .find(|(source_id, _)| source_id.as_str() == "doc-probe")
        .map(|(_, hlc)| hlc)
        .expect("the probe chunk is persisted");
    assert_eq!(
        probe,
        HLC::new(LATER_MILLIS, 1, 1),
        "the probe must continue from the chronologically greatest seed"
    );
    assert_distinct_stamps(&storage, 3, "two seeds and a probe ingested after them");
}

/// A fresh storage instance continues after the latest persisted row when the rows straddle the
/// 2^40 ms boundary (2004-11-03). The full-width columns keep both rows at their true instants, so
/// the seed is the row past the boundary and nothing is wrapped or lifted.
#[test]
fn sqlite_reopen_across_2_pow_40_keeps_stamps_strictly_increasing() {
    let _guard = shared_lock();
    let epoch: i64 = 1 << 40;
    let scratch = ScratchDir::new("epoch-reopen");
    {
        let storage = open_sqlite_estate(&scratch);
        let corpus = open_corpus(&storage);
        corpus.ingest("Document before the 2^40 boundary.", "epoch-a", epoch - 10).unwrap();
        corpus.ingest("Document after the 2^40 boundary.", "epoch-b", epoch + 5).unwrap();
        let stamps = stamps_by_source(&storage);
        assert_eq!(stamps["epoch-a"], HLC::new(epoch - 10, 0, 1));
        assert_eq!(stamps["epoch-b"], HLC::new(epoch + 5, 0, 1));
    }

    // New storage identity forces seeding from SQLite instead of the registry.
    let storage = open_sqlite_estate(&scratch);
    let corpus = open_corpus(&storage);
    corpus.ingest("Document after reopening past the boundary.", "epoch-c", epoch + 5).unwrap();
    let stamps = stamps_by_source(&storage);
    // The seed is B, the chronologically latest row (epoch + 5, 0), so C at B's instant continues
    // at logical 1.
    let expected: BTreeMap<String, HLC> = [
        ("epoch-a".to_string(), HLC::new(epoch - 10, 0, 1)),
        ("epoch-b".to_string(), HLC::new(epoch + 5, 0, 1)),
        ("epoch-c".to_string(), HLC::new(epoch + 5, 1, 1)),
    ].into_iter().collect();
    assert_eq!(stamps, expected);
    let distinct: HashSet<_> = stamps.values().map(|hlc| hlc.packed()).collect();
    assert_eq!(distinct.len(), 3, "packed stamps must be distinct: {stamps:?}");
}

/// A present-day instant exceeds 2^40 ms. The full-width columns hold it whole: a new storage
/// instance seeds from that row and continues after it at the same physical time.
#[test]
fn sqlite_reopen_at_present_day_instant_continues_after_persisted_row() {
    let _guard = shared_lock();
    const PRESENT_DAY_MILLIS: i64 = 1_760_000_000_000;
    let scratch = ScratchDir::new("present-day-reopen");
    {
        let storage = open_sqlite_estate(&scratch);
        open_corpus(&storage).ingest("First present-day document.", "present-a", PRESENT_DAY_MILLIS).unwrap();
    }
    let storage = open_sqlite_estate(&scratch);
    open_corpus(&storage).ingest("Second present-day document.", "present-b", PRESENT_DAY_MILLIS).unwrap();
    let stamps = stamps_by_source(&storage);
    assert_eq!(stamps["present-a"], HLC::new(PRESENT_DAY_MILLIS, 0, 1));
    assert_eq!(stamps["present-b"], HLC::new(PRESENT_DAY_MILLIS, 1, 1));
    assert_distinct_stamps(&storage, 2, "present-day ingests on two storage instances");
}

/// Gate G3: a reopened estate's clock continues strictly after the largest stored stamp. The estate
/// holds a row past 2^40 ms and a row at 1,760,000,000,000 ms. A new storage instance opens over it
/// and stamps at 883,612,800,000 ms (1998), earlier than every row. The stamp is greater than every
/// stored (physical, logical), and its physical time is no greater than the larger of the largest
/// stored physical time and the instant.
#[test]
fn reopened_clock_continues_after_the_largest_stored_stamp() {
    let _guard = shared_lock();
    const PAST_2_POW_40: i64 = (1 << 40) + 1_000;
    const PRESENT_DAY_MILLIS: i64 = 1_760_000_000_000;
    const INSTANT_1998: i64 = 883_612_800_000;
    let scratch = ScratchDir::new("reopen-largest");
    {
        let storage = open_sqlite_estate(&scratch);
        file_chunks(&storage, &[
            seeded_chunk("row-past-2-pow-40", "Row past 2^40 milliseconds.", HLC::new(PAST_2_POW_40, 0, 1)),
            seeded_chunk("row-present-day", "Row at a present-day instant.", HLC::new(PRESENT_DAY_MILLIS, 0, 1)),
        ]);
    }

    // A new storage instance is a new lifetime: the clock seeds from the rows, not the registry.
    let storage = open_sqlite_estate(&scratch);
    open_corpus(&storage)
        .ingest("Document filed after the reopen at 1998.", "doc-1998", INSTANT_1998)
        .expect("ingest after the reopen");

    let stored: Vec<HLC> = persisted_stamps(&storage)
        .into_iter()
        .filter(|(source_id, _)| source_id != "doc-1998")
        .map(|(_, hlc)| hlc)
        .collect();
    assert_eq!(stored.len(), 2, "the two seeded rows are persisted");
    let probe = stamps_by_source(&storage)["doc-1998"];
    for hlc in &stored {
        assert!(
            (probe.physical_time, probe.logical_count) > (hlc.physical_time, hlc.logical_count),
            "the reopened stamp {probe:?} must follow the stored stamp {hlc:?}"
        );
    }
    let largest_stored = stored.iter().map(|hlc| hlc.physical_time).max().expect("stored rows");
    assert!(
        probe.physical_time <= largest_stored.max(INSTANT_1998),
        "the reopened stamp {probe:?} may not advance past the larger of the stored physical time and the instant"
    );
    assert_distinct_stamps(&storage, 3, "two seeded rows and the reopened stamp");
}
