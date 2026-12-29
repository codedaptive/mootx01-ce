// codechi:test zit
use genius_locus_kit::recall::RecallEvidencePath;
use genius_locus_kit::WriteMode;

use crate::encode_intake_support::{capture_frame, hybrid_request, provision_glk_estate, NOW};

// MARK: - THE KEY TEST: regular write → drain → semantic recall finds it

/// A REGULAR write of a fresh drawer, then await_encode_drain(), then a hybrid
/// recall RETURNS that drawer via the BM25 (corpus) lane — i.e. semantic recall
/// now works for normally-captured content. This is the lane that was DARK
/// before the dual-path wiring.
#[test]
fn regular_write_becomes_semantically_searchable_after_drain() {
    let (mut coord, handle) = provision_glk_estate();

    let content = "apple mango banana fruit recall semantic content";
    let drawer = coord
        .capture_with_mode(&handle, capture_frame(content), NOW, WriteMode::Regular)
        .expect("regular capture");

    // Wait for the background drain worker to ingest the drawer into the Corpus.
    coord.await_encode_drain(&handle).expect("await_encode_drain");

    // Hybrid recall on a query that matches the seeded content.
    let result = coord
        .recall_scored(&handle, hybrid_request("fruit mango recall"), NOW + 1)
        .expect("recall_scored");

    // The drawer is returned...
    let hit = result
        .hits
        .iter()
        .find(|h| h.drawer.as_ref().map(|d| d.id.as_str()) == Some(drawer.id.as_str()))
        .expect("regular-written drawer must be recalled after the encode queue drains");
    // ...AND it was found via the CORPUS BM25 lane — the previously-dark
    // semantic lane. This is the load-bearing assertion.
    assert!(
        hit.sources.contains(&RecallEvidencePath::CorpusBm25),
        "the drawer must surface via CorpusBm25 — the semantic lane lit by the \
         encode drain; got {:?}",
        hit.sources
    );
}

// MARK: - IMPATIENT write → immediately searchable, no drain wait

/// An IMPATIENT write returns and the drawer is IMMEDIATELY semantically
/// searchable with NO drain wait — the inline encode (P6) ran before the write
/// returned.
#[test]
fn impatient_write_is_immediately_searchable() {
    let (mut coord, handle) = provision_glk_estate();

    let content = "kingfisher heron osprey wading bird estuary content";
    let drawer = coord
        .capture_with_mode(&handle, capture_frame(content), NOW, WriteMode::Impatient)
        .expect("impatient capture");

    // NO await_encode_drain — impatient encodes inline before returning.
    let result = coord
        .recall_scored(&handle, hybrid_request("heron wading bird"), NOW + 1)
        .expect("recall_scored");

    let hit = result
        .hits
        .iter()
        .find(|h| h.drawer.as_ref().map(|d| d.id.as_str()) == Some(drawer.id.as_str()))
        .expect("impatient-written drawer must be recalled immediately, with no drain wait");
    assert!(
        hit.sources.contains(&RecallEvidencePath::CorpusBm25),
        "impatient drawer must surface via CorpusBm25 immediately; got {:?}",
        hit.sources
    );
}

// MARK: - Regular vs impatient converge on the same searchable state

/// After draining, a regular-written drawer and an impatient-written drawer are
/// both semantically recallable — the two paths converge on the same lit-lane
/// end state.
#[test]
fn regular_and_impatient_converge_on_searchable_state() {
    let (mut coord, handle) = provision_glk_estate();

    let regular = coord
        .capture_with_mode(
            &handle,
            capture_frame("tungsten molybdenum refractory metal alloy"),
            NOW,
            WriteMode::Regular,
        )
        .expect("regular capture");
    let impatient = coord
        .capture_with_mode(
            &handle,
            capture_frame("tungsten carbide cutting tool tip industrial"),
            NOW + 1,
            WriteMode::Impatient,
        )
        .expect("impatient capture");

    coord.await_encode_drain(&handle).expect("await_encode_drain");

    let result = coord
        .recall_scored(&handle, hybrid_request("tungsten metal"), NOW + 2)
        .expect("recall_scored");
    let ids: Vec<&str> = result
        .hits
        .iter()
        .filter_map(|h| h.drawer.as_ref().map(|d| d.id.as_str()))
        .collect();
    assert!(
        ids.contains(&regular.id.as_str()),
        "regular-written drawer must be searchable after drain"
    );
    assert!(
        ids.contains(&impatient.id.as_str()),
        "impatient-written drawer must be searchable"
    );
}
