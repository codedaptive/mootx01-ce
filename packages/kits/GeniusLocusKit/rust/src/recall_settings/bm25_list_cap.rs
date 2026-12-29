// bm25_list_cap: the BM25 lane's list cap at an effort level.

use corpus_kit::encoder::CrossEncoderEffort;

/// The BM25 lane's list cap at `effort`: the level's cap (64, 128, 256, 512)
/// or `frontier_k` when that is deeper, so low is `frontier_k`. The lexical
/// read is 1000 deep, so every cap is a cut of rows the read already ranked.
pub fn bm25_list_cap(effort: CrossEncoderEffort, frontier_k: usize) -> usize {
    let level_cap = match effort {
        CrossEncoderEffort::Low => 64,
        CrossEncoderEffort::Medium => 128,
        CrossEncoderEffort::High => 256,
        CrossEncoderEffort::Ultra => 512,
    };
    frontier_k.max(level_cap)
}
