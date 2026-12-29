// codechi:test rit
// Tests for the Chunker.

use corpus_kit::{chunk, chunk_with_default_hlc, ChunkerConfiguration, CorpusKitError};
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
use substrate_types::hlc::{HLCGenerator, HLC};

/// SPEC I-26, B-1; twin ChunkerTests.refusedChunkCallCommitsNoStampOfItsOwn.
#[test]
fn refused_chunk_call_commits_no_stamp_of_its_own() {
    let config = ChunkerConfiguration::new(30, 0, true);
    let text = "Sentence. ".repeat(20);
    let mut fixture_clock = HLCGenerator::new(1);
    assert!(chunk(&text, "top", config, &mut fixture_clock, 1_000).unwrap().len() >= 2);
    let mut clock = HLCGenerator::with_state(1, i64::MAX, 65_534);
    let before = clock.current_time();
    let result = chunk(&text, "top", config, &mut clock, 1_000);
    assert!(matches!(result, Err(CorpusKitError::CounterExhausted)));
    assert_eq!(clock.current_time(), before);
}

#[test]
fn chunker_short_input_is_one_chunk() {
    let mut hlc = HLCGenerator::new(1);
    let config = ChunkerConfiguration::new(800, 100, true);
    let chunks = chunk("Hello world.", "src-1", config, &mut hlc, 1_000).expect("chunk");
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].source_id, "src-1");
    assert_eq!(chunks[0].start_offset, 0);
    assert_eq!(chunks[0].text, "Hello world.");
}

#[test]
fn chunker_splits_when_target_exceeded() {
    // Three sentences of ~40 chars each; target 60 forces splits.
    let text =
        "Alpha sentence number one. Bravo sentence number two. Charlie sentence number three.";
    let mut hlc = HLCGenerator::new(1);
    let config = ChunkerConfiguration::new(60, 10, true);
    let chunks = chunk(text, "src-2", config, &mut hlc, 1_000).expect("chunk");
    assert!(
        chunks.len() >= 2,
        "expected at least 2 chunks, got {}",
        chunks.len()
    );
    // Every chunk should be non-empty and carry the source id.
    for c in &chunks {
        assert!(!c.text.is_empty());
        assert_eq!(c.source_id, "src-2");
    }
}

#[test]
fn chunker_respects_sentence_disabled() {
    let text = "no sentence boundaries here just one giant line";
    let mut hlc = HLCGenerator::new(1);
    let config = ChunkerConfiguration::new(20, 0, false);
    let chunks = chunk(text, "src-3", config, &mut hlc, 1_000).expect("chunk");
    // With respect_sentences=false the whole text is one segment;
    // since buf_len + seg_len <= target check only triggers on
    // buffer.is_empty path, the entire input lands in one chunk.
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].text, text);
}

#[test]
fn chunker_hlc_advances_per_chunk() {
    let text = "First. Second. Third. Fourth. Fifth.";
    let mut hlc = HLCGenerator::new(1);
    let config = ChunkerConfiguration::new(10, 2, true);
    let chunks = chunk(text, "src-4", config, &mut hlc, 1_000).expect("chunk");
    assert!(chunks.len() >= 2);
    // HLCs should be monotonically non-decreasing on physical time
    // or strictly increasing on logical count when physical_time
    // ties (deterministic per the HLCGenerator contract).
    for i in 1..chunks.len() {
        let prev = chunks[i - 1].hlc;
        let cur = chunks[i].hlc;
        let prev_key = (prev.physical_time, prev.logical_count);
        let cur_key = (cur.physical_time, cur.logical_count);
        assert!(
            cur_key >= prev_key,
            "HLCs must not regress: {:?} -> {:?}",
            prev_key,
            cur_key
        );
    }
}

/// `chunk_with_default_hlc` is `chunk` over a fresh node-1 generator: the same chunks (ids,
/// offsets, text), stamps starting at (now, 0, 1) and ascending, and every call restarts at
/// (now, 0, 1). The restart is the defining difference from the estate chunk clock, which
/// continues across calls (CORPUSKIT_SPEC I-26).
#[test]
fn chunk_with_default_hlc_matches_chunk_over_a_fresh_generator_and_restarts_per_call() {
    const NOW: i64 = 1_000;
    let text = "First. Second. Third. Fourth. Fifth.";
    let config = ChunkerConfiguration::new(10, 2, true);
    let mut fresh = HLCGenerator::new(1);
    let expected = chunk(text, "src-default", config, &mut fresh, NOW).expect("chunk");
    let first = chunk_with_default_hlc(text, "src-default", config, NOW).expect("chunk");
    // Fixture guard: one chunk would leave "ascending" vacuous.
    assert!(first.len() >= 2, "fixture must yield several chunks, got {}", first.len());

    let shape = |chunks: &[corpus_kit::Chunk]| -> Vec<(String, usize, String)> {
        chunks.iter().map(|c| (c.id.to_string(), c.start_offset, c.text.clone())).collect()
    };
    assert_eq!(shape(&first), shape(&expected), "same chunks as chunk over a fresh generator");
    let stamps: Vec<HLC> = first.iter().map(|c| c.hlc).collect();
    let expected_stamps: Vec<HLC> = expected.iter().map(|c| c.hlc).collect();
    assert_eq!(stamps, expected_stamps, "same stamps as chunk over a fresh node-1 generator");
    assert_eq!(stamps[0], HLC::new(NOW, 0, 1), "the first stamp is (now, 0, 1)");
    for pair in stamps.windows(2) {
        assert!(pair[1] > pair[0], "stamps must ascend: {:?} -> {:?}", pair[0], pair[1]);
    }

    let second = chunk_with_default_hlc(text, "src-default", config, NOW).expect("chunk");
    assert_eq!(second[0].hlc, HLC::new(NOW, 0, 1), "a second call restarts at (now, 0, 1)");
    assert_eq!(
        second.iter().map(|c| c.hlc).collect::<Vec<_>>(),
        stamps,
        "each call draws from its own fresh generator"
    );
}

#[test]
fn chunker_empty_input_emits_no_chunks() {
    let mut hlc = HLCGenerator::new(1);
    let config = ChunkerConfiguration::default();
    let chunks = chunk("", "src-5", config, &mut hlc, 1_000).expect("chunk");
    assert!(chunks.is_empty());
}

/// Gate G6: `chunk` refuses instead of trapping. A caller-owned generator at (i64::MAX, i32::MAX)
/// needs physical time past i64::MAX for its first stamp, so the call returns CounterExhausted, and
/// the generator is left as it was. A retry on the same generator is refused the same way.
#[test]
fn chunk_refuses_at_the_true_top_and_leaves_the_generator_unchanged() {
    let mut hlc = HLCGenerator::with_state(1, i64::MAX, i32::MAX);
    let before = hlc.current_time();
    let config = ChunkerConfiguration::new(800, 100, true);
    for attempt in 0..2 {
        let refused = chunk("Refused at the top.", "src-top", config, &mut hlc, 1_000);
        assert!(
            matches!(refused, Err(CorpusKitError::CounterExhausted)),
            "attempt {attempt} must be refused with CounterExhausted"
        );
        assert_eq!(hlc.current_time(), before, "a refused call leaves the caller's generator unchanged");
    }
}
