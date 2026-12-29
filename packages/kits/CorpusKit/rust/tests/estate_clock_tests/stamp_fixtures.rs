// Stamp fixtures: the import items, carry chunks and stamp readers the import_stamps and
// logical_carry tests use.
// Past 150 lines: the fixtures the import_stamps and logical_carry tests share; one setup file keeps them in one place.
use super::*;

/// Items in the import comparison. The sharded import cuts its input into work slices of 2,500
/// (`IMPORT_SHARD_ITEMS` in `rust/src/corpus/import_shard_items.rs`), so 2,501 is the smallest
/// fixture spanning two slices: one full slice and one item in the next. The fixture guarantees
/// the two-slice boundary only. It does not fix the shard file count: files are created lazily
/// per worker, and one worker can take both slices.
pub(crate) const IMPORT_ITEMS: usize = 2_501;

/// The base instant of the import items. Each item adds 0..=10 ms to it, so the input repeats
/// instants and steps back and forth. That exercises the logical counter and the regressions.
pub(crate) const IMPORT_BASE_MILLIS: i64 = 1_000_000;

/// The items for the import comparison, in the `(text, source_id, now_millis)` shape that
/// `ingest_batch_import` takes. Every `IMPORT_LONG_ITEM_STRIDE`th item (0, 500, ..., 2500) is
/// `long_import_text`, which files three chunks; every other text is one short sentence and files
/// one chunk.
pub(crate) fn import_items() -> Vec<(String, String, i64)> {
    (0..IMPORT_ITEMS)
        .map(|n| {
            let now = IMPORT_BASE_MILLIS + ((n * 37) % 11) as i64;
            let text = if is_long_import_item(n) {
                long_import_text(n)
            } else {
                format!("Import document {n} is one sentence.")
            };
            (text, format!("import-doc-{n}"), now)
        })
        .collect()
}

/// Every item whose index is a multiple of this files three chunks instead of one.
pub(crate) const IMPORT_LONG_ITEM_STRIDE: usize = 500;

/// Chunks each long import item files.
pub(crate) const IMPORT_LONG_ITEM_CHUNKS: usize = 3;

/// Whether import item `n` is one of the multi-chunk items.
pub(crate) fn is_long_import_item(n: usize) -> bool {
    n % IMPORT_LONG_ITEM_STRIDE == 0
}

/// The number of long items in the import fixture: 0, 500, 1000, 1500, 2000 and 2500.
pub(crate) fn long_import_item_count() -> usize {
    (0..IMPORT_ITEMS).filter(|&n| is_long_import_item(n)).count()
}

/// Three sentences of about 480 characters each, unique to item `n`. Against the default chunker
/// (target 800, overlap 100, sentence respect on) a sentence between 400 and 700 characters yields
/// three chunks: the second sentence does not fit beside the first, and the third does not fit
/// beside the 100-character overlap plus the second. `assert_serial_and_sharded_import_agree`
/// checks the count against the public chunker before it imports.
pub(crate) fn long_import_text(n: usize) -> String {
    (0..IMPORT_LONG_ITEM_CHUNKS)
        .map(|k| {
            let mut sentence = format!("Import document {n} long sentence {k} carries filler");
            while sentence.chars().count() < 479 {
                sentence.push_str(" alpha");
            }
            sentence.push('.');
            sentence
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The persisted stamps keyed by (source, chunk start offset), for fixtures where one source files
/// several chunks. Panics if two chunks of one source share a start offset, since the key would
/// then lose a stamp.
pub(crate) fn stamps_by_source_and_offset(storage: &Arc<dyn Storage>) -> BTreeMap<(String, usize), HLC> {
    let store = BundleStore::open(Arc::clone(storage)).expect("open bundle store over the estate");
    let mut by_key = BTreeMap::new();
    for persisted in store.all_chunks(None).expect("read every persisted chunk") {
        let key = (persisted.source_id.clone(), persisted.start_offset);
        let previous = by_key.insert(key, persisted.hlc);
        assert!(
            previous.is_none(),
            "source {} persisted two chunks at offset {}",
            persisted.source_id,
            persisted.start_offset
        );
    }
    by_key
}

/// The number of persisted chunks for each source in `stamps`.
pub(crate) fn chunks_per_source(stamps: &BTreeMap<(String, usize), HLC>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for (source_id, _) in stamps.keys() {
        *counts.entry(source_id.clone()).or_insert(0) += 1;
    }
    counts
}

/// Run the same items through the public `ingest_batch_import` on an InMemory estate (its serial
/// body) and on a scratch SQLite estate (its sharded body), both over `seed` or an empty estate.
/// The backend assertion on the serial storage and the sweep probe on the sharded one confirm that
/// each estate took the path it names. Then require the exact persisted chunk count in each estate
/// (seed row, plus one chunk per short item and three per long item), three chunks for every long
/// item, the same decoded stamp for every (source, chunk offset), and every persisted stamp in each
/// estate to be distinct.
pub(crate) fn assert_serial_and_sharded_import_agree(seed: Option<HLC>, context: &str) {
    let items = import_items();
    let seeded_rows = usize::from(seed.is_some());

    // Fixture guard: the long items must chunk into exactly three chunks under the default
    // chunker, or the counts below would not test multi-chunk stamping.
    for (text, source_id, now) in items.iter().filter(|(_, source_id, _)| {
        let n: usize = source_id.trim_start_matches("import-doc-").parse().expect("item index");
        is_long_import_item(n)
    }) {
        let preview = chunk_with_default_hlc(text, source_id, ChunkerConfiguration::default(), *now)
            .expect("preview chunking of a fixture item");
        assert_eq!(
            preview.len(),
            IMPORT_LONG_ITEM_CHUNKS,
            "fixture: {source_id} must split into {IMPORT_LONG_ITEM_CHUNKS} chunks"
        );
    }
    let long_items = long_import_item_count();
    assert_eq!(long_items, 6, "fixture: items 0, 500, 1000, 1500, 2000 and 2500 are long");

    // The sharded path needs a SQLite estate and more than one slice's worth of items.
    assert!(items.len() > 2_500, "fixture: the input must span two import slices");

    // The serial side is an InMemory estate. It has no directory, so there is no shard sweep to
    // probe; the public import's dispatch sends every non-SQLite estate to the serial body, and
    // this assertion makes the same backend test the dispatch makes.
    let serial_storage = open_in_memory_estate();
    assert!(
        !matches!(serial_storage.configuration().backend, BackendConfiguration::Sqlite { .. }),
        "{context}: the serial side must be a non-SQLite estate, or the public import takes the sharded body"
    );
    if let Some(seed) = seed {
        file_chunks(&serial_storage, &[seeded_chunk("seed-row", "Seed row filed before the import.", seed)]);
    }
    open_corpus(&serial_storage)
        .ingest_batch_import(&items)
        .expect("serial import on an InMemory estate");
    let serial = stamps_by_source_and_offset(&serial_storage);

    let sharded_scratch = ScratchDir::new("sharded-import");
    let sharded_storage = open_sqlite_estate(&sharded_scratch);
    let sharded_probe = plant_shard_sweep_probe(&sharded_scratch);
    if let Some(seed) = seed {
        file_chunks(&sharded_storage, &[seeded_chunk("seed-row", "Seed row filed before the import.", seed)]);
    }
    open_corpus(&sharded_storage)
        .ingest_batch_import(&items)
        .expect("sharded import on a SQLite estate");
    assert!(
        !sharded_probe.exists(),
        "{context}: the public import on SQLite must take the sharded path, whose shard sweep deletes the probe"
    );
    let sharded = stamps_by_source_and_offset(&sharded_storage);

    // Seed row + 2,495 one-chunk items + 6 x 3: 2,514 seeded, 2,513 unseeded.
    let expected_rows =
        seeded_rows + (IMPORT_ITEMS - long_items) + long_items * IMPORT_LONG_ITEM_CHUNKS;
    assert_eq!(
        expected_rows,
        if seed.is_some() { 2_514 } else { 2_513 },
        "fixture: expected persisted chunk count"
    );
    assert_eq!(serial.len(), expected_rows, "{context}: serial import persisted the wrong chunk count");
    assert_eq!(sharded.len(), expected_rows, "{context}: sharded import persisted the wrong chunk count");
    let serial_counts = chunks_per_source(&serial);
    let sharded_counts = chunks_per_source(&sharded);
    for (_, source_id, _) in &items {
        let n: usize = source_id.trim_start_matches("import-doc-").parse().expect("item index");
        let expected = if is_long_import_item(n) { IMPORT_LONG_ITEM_CHUNKS } else { 1 };
        assert_eq!(serial_counts.get(source_id).copied(), Some(expected), "{context}: serial chunks for {source_id}");
        assert_eq!(sharded_counts.get(source_id).copied(), Some(expected), "{context}: sharded chunks for {source_id}");
    }
    assert_eq!(
        sharded.keys().collect::<Vec<_>>(),
        serial.keys().collect::<Vec<_>>(),
        "{context}: serial and sharded import persisted different (source, offset) chunks"
    );
    for (key, serial_stamp) in &serial {
        assert_eq!(
            sharded.get(key),
            Some(serial_stamp),
            "{context}: the stamp for {} at offset {} differs between serial and sharded import",
            key.0,
            key.1
        );
    }
    assert_distinct_stamps(&serial_storage, expected_rows, &format!("{context}, serial import"));
    assert_distinct_stamps(&sharded_storage, expected_rows, &format!("{context}, sharded import"));
}

/// The instant every carry stamp names. It equals the instant of the vector
/// `logical_carry_after_65536_stamps_at_one_instant` in `Tests/SharedVectors/chunk_clock_vectors.json`,
/// so the expected values below are that vector's tail values.
pub(crate) const CARRY_INSTANT: i64 = 1_000;

/// `count` single-chunk texts through the public `chunk` at `CARRY_INSTANT`, all drawing from
/// `generator`. Sentence respect is off, so the segmenter is not on the path. Each text is one
/// segment and one chunk. `tag` keeps the source ids of separate calls apart.
pub(crate) fn carry_chunks(generator: &mut HLCGenerator, count: usize, tag: &str) -> Vec<Chunk> {
    let config = ChunkerConfiguration::new(800, 100, false);
    (0..count)
        .map(|n| {
            let text = format!("Carry document {tag} {n}.");
            let source_id = format!("carry-{tag}-{n}");
            let produced = chunk(&text, &source_id, config, generator, CARRY_INSTANT)
                .expect("a carry inside the clock's range is stamped, not refused");
            assert_eq!(produced.len(), 1, "carry text {n} must yield one chunk");
            produced.into_iter().next().expect("one chunk")
        })
        .collect()
}

/// The stamps of `count` chunks drawn from `generator` at `CARRY_INSTANT`.
pub(crate) fn chunk_stamps(generator: &mut HLCGenerator, count: usize, tag: &str) -> Vec<HLC> {
    carry_chunks(generator, count, tag).into_iter().map(|stamped| stamped.hlc).collect()
}

/// The logical count the boundary generator starts at. `send` at an unchanged instant adds one, so
/// the four stamps are logical 65,534 and 65,535 (the last two values of the 16-bit field), then
/// the two carried stamps. Seeding at 65,535 would carry on the first stamp, so none of the four
/// emitted chunks would be below the carry; the preseeded state is not an emitted chunk.
pub(crate) const CARRY_SEED_LOGICAL: i32 = 65_533;

/// The four chunks that straddle the logical carry. A generator seeded at
/// `(CARRY_INSTANT, CARRY_SEED_LOGICAL)` reaches the carry in four public `chunk` calls, where
/// a fresh generator takes 65,538 to reach the same stamps. The state it resumes from is the state
/// 65,534 earlier stamps at `CARRY_INSTANT` leave behind (`HLCGenerator::send` keeps the last
/// physical and logical pair).
pub(crate) fn carry_boundary_chunks() -> Vec<Chunk> {
    let mut generator = HLCGenerator::with_state(1, CARRY_INSTANT, CARRY_SEED_LOGICAL);
    carry_chunks(&mut generator, 4, "boundary")
}

/// The four stamps `carry_boundary_chunks` must produce, node 1: the last two logical values of
/// the 16-bit field at `CARRY_INSTANT`, then the carry to the next millisecond and the stamp after
/// it. These are the tail values of the vector `logical_carry_after_65536_stamps_at_one_instant`.
pub(crate) fn expected_boundary_stamps() -> Vec<HLC> {
    vec![
        HLC::new(CARRY_INSTANT, 65_534, 1),
        HLC::new(CARRY_INSTANT, 65_535, 1),
        HLC::new(CARRY_INSTANT + 1, 0, 1),
        HLC::new(CARRY_INSTANT + 1, 1, 1),
    ]
}
