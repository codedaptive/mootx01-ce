// recall.rs: one function of 228 lines; stays whole under the small-files conversion's no-logic-change rule.

use super::HybridRecallConfiguration;
use crate::bundle_store::BundleStore;
use crate::candidate_window;
use crate::engine::inverted_index_store::InvertedIndexStore;
use crate::tokenizer::default_keyword_tokens;
use crate::chunk::ScoredChunk;
use crate::engine::fusion::fuse;
use crate::engine::sparse_types::LaneTag;
use crate::error::{CorpusKitError, CorpusKitResult};
use engram_lib::Engram;
use intellectus_lib::{report, StatSample};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;
use synapsekit::VectorStore;

/// Retrieve top-k chunks by hybrid (vector + keyword) scoring.
///
/// Both the vector pass (Hamming kNN) and keyword pass (BM25) produce
/// ranked candidate lists. These are fused using generalized RRF via
/// `engine::fusion::fuse` — the `LaneTag::BinaryDense` lane carries
/// vector hits and `LaneTag::Sparse` carries BM25 hits.
///
/// The keyword lane queries `InvertedIndexStore` (SQLite-backed). `default_keyword_tokens`
/// tokenizes the query with the vocabulary used at ingest.
///
/// Telemetry: emits `corpuskit.recall.latency_ms`,
/// `corpuskit.recall.vector_result_count`,
/// `corpuskit.recall.keyword_result_count`, and
/// `corpuskit.recall.result_count` when monitoring is enabled
/// (off by default). All four are emitted at the operation
/// boundary after the result is assembled — they cannot affect
/// the return value. Off-path: single `AtomicBool::load + branch`
/// per call via the `report!` macro.
// Eight parameters: the probe, query, model, limit, config and the three substrate handles
// (vector_store, inverted_index, bundle_store) are each a distinct input recall needs.
// Bundling them into a struct would obscure the call site and change the signature
// the Swift port exposes, so the lint is allowed on purpose.
#[allow(clippy::too_many_arguments)]
pub fn recall(
    probe: &Engram,
    query: &str,
    model_id: &str,
    limit: usize,
    vector_store: &VectorStore,
    inverted_index: &InvertedIndexStore,
    bundle_store: &BundleStore,
    config: HybridRecallConfiguration,
) -> CorpusKitResult<Vec<ScoredChunk>> {
    if limit == 0 {
        return Ok(Vec::new());
    }
    // Capture start time before the retrieval work. The computed latency
    // is forwarded to the sink only when monitoring is enabled (inside
    // the report! macro's if-enabled guard).
    let start_ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);

    let candidate_k = candidate_window::initial(limit, 32);
    let allowed = bundle_store.recall_sources()?;
    let accepts = |id: &str| Uuid::parse_str(id).is_ok_and(|id| allowed.contains_key(&id));
    // The binary API has no admission callback. Grow until enough admissible
    // candidates survive or the store is exhausted; a fixed overfetch cannot
    // keep a valid hit behind an arbitrary number of erased chunks.
    let mut fetch = candidate_k;
    let vector_results = loop {
        let found = vector_store.find_nearest(probe, model_id, fetch)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        let exhausted = found.len() < fetch;
        let mut admitted: Vec<_> = found.into_iter().filter(|hit| accepts(&hit.item_id)).collect();
        if exhausted || admitted.len() >= candidate_k {
            admitted.truncate(candidate_k);
            break admitted;
        }
        fetch = fetch.checked_mul(2).ok_or_else(|| CorpusKitError::StoreUnavailable("binary candidate bound overflow".into()))?;
    };

    // Tokenise with the vocabulary the indexed chunks were built with.
    // `default_keyword_tokens` is the canonical tokenizer, shared with ingest-time indexing.
    let query_tokens = default_keyword_tokens(query);
    // The scoped keyword read admits chunks before top-k so covered chunks
    // cannot displace live hits. Storage failures propagate to the caller.
    let sparse_hits = inverted_index.top_k_within(
        &query_tokens, candidate_k, Default::default(), &accepts,
    ).map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;

    // Map SparseHit (item_id: String, impact: f32) → (Uuid, f32) for the
    // keyword-lane builder. Hits whose item_id is not a valid UUID are dropped
    // (should not occur since InvertedIndexStore only receives chunk UUID strings).
    let keyword_results: Vec<(Uuid, f32)> = sparse_hits
        .iter()
        .filter_map(|hit| {
            Uuid::parse_str(&hit.item_id).ok().map(|u| (u, hit.impact))
        })
        .collect();

    // Capture raw counts before the vecs are consumed by the fusion loop.
    // These are emitted as telemetry metrics at the operation boundary below.
    let vector_result_count = vector_results.len();
    let keyword_result_count = keyword_results.len();

    // Build per-lane ranked inputs for the generalized Fusion engine.
    //
    // Vector lane (BinaryDense): find_nearest returns hits sorted by
    // Hamming distance ascending — index 0 = rank 1.
    // Raw score = Hamming distance (u32 cast to f32); lower = closer.
    //
    // Keyword lane (Sparse): InvertedIndexStore.top_k returns SparseHit
    // (item_id: String, impact: f32); these are mapped to (Uuid, f32)
    // above — sorted by BM25 score descending, index 0 = rank 1.
    // Raw score = BM25 score f32.
    //
    // Both ranked lists are built as Vec<(String, usize)> using the
    // chunk UUID string as item_id — the same join key used by
    // bundle_store.get_many.

    let mut vector_ranked: Vec<(String, usize)> = Vec::new();
    let mut vector_score_map: HashMap<String, f32> = HashMap::new();
    for (idx, hit) in vector_results.iter().enumerate() {
        // Skip items whose item_id is not a valid UUID — they cannot be
        // hydrated by bundle_store and are not in the corpus.
        // Parse through Uuid and re-emit .to_string() so the key is always the Rust
        // canonical lowercase-hyphenated form (e.g. "a1b2c3d4-..."). Without this, a
        // vector hit stored with an uppercase UUID string (common from Apple-side exports)
        // uses a different map key than a keyword hit for the same memory, and the two
        // contributions never fuse.
        let parsed = match Uuid::parse_str(&hit.item_id) {
            Ok(u) => u,
            Err(_) => continue,
        };
        let canonical_id = parsed.to_string();
        vector_ranked.push((canonical_id.clone(), idx + 1));
        // Hamming distance as f32; lower = closer to probe.
        vector_score_map.insert(canonical_id, hit.distance as f32);
    }

    let mut keyword_ranked: Vec<(String, usize)> = Vec::new();
    let mut keyword_score_map: HashMap<String, f32> = HashMap::new();
    for (idx, (id, score)) in keyword_results.iter().enumerate() {
        // id is Uuid-typed; .to_string() is always lowercase-hyphenated in Rust
        // — the same canonical form used for vector hits above.
        let item_id = id.to_string();
        keyword_ranked.push((item_id.clone(), idx + 1));
        keyword_score_map.insert(item_id, *score);
    }

    // Delegate fusion to engine::fusion::fuse. BinaryDense and Sparse
    // are the canonical lane names for these two retrieval paths
    // (arch spec §2.4, LaneTag definition).
    let mut ranked_lists: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    ranked_lists.insert(LaneTag::BinaryDense, vector_ranked);
    ranked_lists.insert(LaneTag::Sparse, keyword_ranked);

    let mut lane_scores_map: HashMap<LaneTag, HashMap<String, f32>> = HashMap::new();
    lane_scores_map.insert(LaneTag::BinaryDense, vector_score_map);
    lane_scores_map.insert(LaneTag::Sparse, keyword_score_map);

    let mut weights: HashMap<LaneTag, f32> = HashMap::new();
    weights.insert(LaneTag::BinaryDense, config.vector_weight as f32);
    weights.insert(LaneTag::Sparse, config.keyword_weight as f32);

    let mut fused_hits = fuse(
        &ranked_lists,
        Some(&lane_scores_map),
        &weights,
        config.rrf_k as f32,
    );

    // Apply the limit. fuse returns a fully sorted list; truncate to top-k.
    fused_hits.truncate(limit);

    // Hydrate chunks from bundle_store using UUID primary keys.
    // Items whose item_id is not a valid UUID are dropped here (they
    // were included in fusion but cannot be hydrated).
    let uuids: Vec<Uuid> = fused_hits
        .iter()
        .filter_map(|h| Uuid::parse_str(&h.item_id).ok())
        .collect();
    let chunks = bundle_store.get_many(&uuids, None)?;
    let by_id: HashMap<Uuid, _> = chunks.into_iter().map(|c| (c.id, c)).collect();

    // Build the output list in fused-score order.
    // Per-lane raw scores from FusedHit.per_lane feed ScoredChunk
    // subscores: BinaryDense → vector_score, Sparse → keyword_score.
    let mut out = Vec::with_capacity(fused_hits.len());
    for hit in &fused_hits {
        let Ok(uuid) = Uuid::parse_str(&hit.item_id) else {
            continue;
        };
        let Some(chunk) = by_id.get(&uuid) else {
            continue;
        };
        let vector_score = hit.per_lane.get(&LaneTag::BinaryDense).copied();
        let keyword_score = hit.per_lane.get(&LaneTag::Sparse).copied();
        // vector_score: presence in per_lane[BinaryDense] determines Some/None.
        // A raw value of 0.0 (Hamming distance 0) is the BEST possible match —
        // the probe is identical to the stored engram. Mapping distance 0 to
        // None would silently discard the highest-quality vector hit, misleading
        // None-checking callers. Pass vector_score through unchanged.
        //
        // keyword_score: BM25 scores are strictly positive for any match, so
        // a zero value reliably indicates the keyword lane did not contribute.
        out.push(
            ScoredChunk::new(chunk.clone(), hit.fused_score).with_subscores(
                vector_score,
                match keyword_score {
                    Some(k) if k != 0.0 => Some(k),
                    _ => None,
                },
            ),
        );
    }

    // Emit recall telemetry at the operation boundary, after the result
    // is assembled. The report! macro evaluates the argument only when
    // monitoring is enabled; when disabled it is a single AtomicBool
    // load + branch with no allocation.
    //
    // corpuskit.recall.latency_ms: wall time for the full pipeline.
    // corpuskit.recall.vector_result_count: raw vector hits before RRF.
    // corpuskit.recall.keyword_result_count: raw keyword hits before RRF.
    // corpuskit.recall.result_count: final output count after hydration.
    let end_ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let result_count = out.len();
    let vector_count = vector_result_count;
    let keyword_count = keyword_result_count;
    let model_tag = model_id.to_string();
    report!(StatSample::metric(
        "corpuskit.recall.latency_ms".to_string(),
        (end_ts - start_ts) * 1000.0,
        [("kit".to_string(), "CorpusKit".to_string()),
         ("model_id".to_string(), model_tag.clone())]
            .into_iter().collect(),
        end_ts,
    ));
    report!(StatSample::metric(
        "corpuskit.recall.vector_result_count".to_string(),
        vector_count as f64,
        [("kit".to_string(), "CorpusKit".to_string()),
         ("model_id".to_string(), model_tag.clone())]
            .into_iter().collect(),
        end_ts,
    ));
    report!(StatSample::metric(
        "corpuskit.recall.keyword_result_count".to_string(),
        keyword_count as f64,
        [("kit".to_string(), "CorpusKit".to_string()),
         ("model_id".to_string(), model_tag.clone())]
            .into_iter().collect(),
        end_ts,
    ));
    report!(StatSample::metric(
        "corpuskit.recall.result_count".to_string(),
        result_count as f64,
        [("kit".to_string(), "CorpusKit".to_string()),
         ("model_id".to_string(), model_tag)]
            .into_iter().collect(),
        end_ts,
    ));

    Ok(out)
}
