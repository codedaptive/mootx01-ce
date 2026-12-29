// codechi:test rit
use crate::attached_corpus::register_attached;

use super::support::{cap_frame, index_drawer, make_corpus, open_one, NOW};

// ---------------------------------------------------------------------------
// E1: corpus no longer recalls the expunged drawer after expunge
// ---------------------------------------------------------------------------

/// After GLK expunge, `Corpus::recall` with a matching query no longer
/// returns any chunks for the expunged drawer. The corpus BM25 and vector
/// index entries are removed by GLK's `remove_content(row_id)` on the
/// registered corpus; recall reads the index, not the drawer, so the miss
/// proves the removal.
#[test]
fn e1_expunge_removes_drawer_from_corpus_recall() {
    let (mut coord, h) = open_one();

    let content = "xenon krypton argon noble gas periodic table element";
    let drawer = coord
        .capture(&h, cap_frame(content), NOW)
        .expect("capture");

    // Wire the attached corpus; index the captured drawer under its id.
    let corpus = make_corpus(&coord, &h);
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Verify corpus recalls the chunk BEFORE expunge.
    let before = corpus
        .recall("noble gas argon", 10)
        .expect("recall before");
    let found_before = before.iter().any(|sc| sc.id == drawer.id);
    assert!(
        found_before,
        "corpus must recall drawer '{}' before expunge; got {} hit(s)",
        drawer.id,
        before.len()
    );

    // Expunge via GLK coordinator — triggers cross-kit vector delete.
    coord
        .expunge(&h, &drawer.id, "privacy delete test", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    // Verify corpus NO LONGER recalls the chunk after expunge.
    let after = corpus
        .recall("noble gas argon", 10)
        .expect("recall after");
    let found_after = after.iter().any(|sc| sc.id == drawer.id);
    assert!(
        !found_after,
        "corpus must NOT recall drawer '{}' after expunge; the vector and BM25 index entries must be purged",
        drawer.id
    );
}

// ---------------------------------------------------------------------------
// E2: corpus.remove was invoked — chunk count for the source_id drops to zero
// ---------------------------------------------------------------------------

/// After GLK expunge, the Corpus has no more chunks with the expunged drawer's
/// source_id in BM25 recall results. This verifies the cross-kit delete acted on
/// the correct source_id (the drawer id, which the attached corpus indexes under).
///
/// Parity of Swift `expungeRemovesChunksFromCorpusRecallIndex`.
#[test]
fn e2_expunge_clears_chunks_for_source_in_corpus() {
    let (mut coord, h) = open_one();

    let content = "osmium iridium platinum dense transition metal element";
    let drawer = coord
        .capture(&h, cap_frame(content), NOW)
        .expect("capture");

    let corpus = make_corpus(&coord, &h);
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Confirm BM25 returns the drawer's source before expunge.
    let before_sources = corpus.bm25_top_k_by_source("platinum transition metal", 10).expect("bm25 read");
    let sources_before: Vec<_> = before_sources
        .iter()
        .filter(|(sid, _)| sid == &drawer.id)
        .collect();
    assert!(
        !sources_before.is_empty(),
        "corpus must surface drawer '{}' in bm25_top_k_by_source before expunge",
        drawer.id
    );

    coord
        .expunge(&h, &drawer.id, "chunk-level verification", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    // After expunge: source_id must not appear in BM25 results.
    let after_sources = corpus.bm25_top_k_by_source("platinum transition metal", 10).expect("bm25 read");
    let sources_after: Vec<_> = after_sources
        .iter()
        .filter(|(sid, _)| sid == &drawer.id)
        .collect();
    assert!(
        sources_after.is_empty(),
        "corpus must NOT surface expunged drawer '{}' in bm25_top_k_by_source; \
         corpus.remove must have cleared the BM25 index entry",
        drawer.id
    );
}
