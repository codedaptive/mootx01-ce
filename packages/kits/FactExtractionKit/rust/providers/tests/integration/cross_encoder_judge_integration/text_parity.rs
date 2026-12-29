use fact_extraction_kit_providers::cross_encoder_judge_text::{
    claim, pack_chunks, split_sentences, CrossEncoderPromptFormat, CHUNK_TOKENS,
};

use super::support::{edges, tokenizer, vectors};
use crate::judge_candidate::judge_candidate as candidate;

#[test]
fn claim_renderer_matches_vectors() {
    let v = vectors();
    assert_eq!(v.cases.len(), 20);
    assert_eq!(v.extra_cases.len(), 4);
    for row in v.cases.iter().chain(&v.extra_cases) { assert_eq!(claim(&candidate(&row.claim)), row.claim, "{}", row.row_id); }
}

#[test]
fn tokenizer_matches_edges() {
    let t = tokenizer();
    let edges = edges();
    assert_eq!(edges.encodings.len(), 14);
    for e in edges.encodings { assert_eq!(t.encode(&e.text), e.ids, "{:?}", e.text); }
}

#[test]
fn split_and_pack_match_edges() {
    let t = tokenizer();
    for e in edges().packing {
        let sentences = split_sentences(&e.text, CrossEncoderPromptFormat::ChunkmaxV1);
        assert_eq!(sentences, e.sentences, "{:?}", e.text);
        assert_eq!(pack_chunks(&sentences, 400, |s| t.encode(s).len()), e.chunks, "{:?}", e.text);
    }
    assert_eq!(CHUNK_TOKENS, 400);
}

#[test]
fn pair_ids_match_edges() {
    let t = tokenizer();
    for p in edges().pairs { assert_eq!(t.pair_ids(&p.chunk, &p.claim, 512), p.ids); }
}

#[test]
fn chunks_and_pair_ids_match_vectors() {
    let t = tokenizer();
    let v = vectors();
    for row in v.cases.iter().chain(&v.extra_cases).filter(|r| !r.over_limit) {
        let chunks = pack_chunks(&split_sentences(&row.text, CrossEncoderPromptFormat::ChunkmaxV1), 400, |s| t.encode(s).len());
        assert_eq!(chunks, row.chunks.iter().map(|c| c.text.clone()).collect::<Vec<_>>(), "{}", row.row_id);
        for (text, expected) in chunks.iter().zip(&row.chunks) {
            assert_eq!(t.pair_ids(text, &row.claim, 512), expected.input_ids, "{}", row.row_id);
        }
    }
}
