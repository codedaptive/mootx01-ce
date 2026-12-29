//! `CrossEncoderProfile` — one packaged cross encoder and the operating
//! limits the retrieval-time rerank stage applies with it.
//!
//! A cross encoder scores (query, span) PAIRS to one relevance logit; it has
//! no vector geometry, no pooling and no span index, so it is a sibling of
//! `EncoderModelSpec`, not a variant of it. Nothing about a profile is
//! persisted per estate: the packaged profile is fixed, and the estate
//! manifest may replace the three pool limits (GeniusLocusKit's
//! `cross_encoder_pool`, `cross_encoder_head`, `cross_encoder_spans`).
//!
//! `CrossEncoderEffort` is the server's recall effort level: the pool, head
//! and spans each level runs the one profile under (the matched-passage-500
//! depth-ceiling study). `Low` is the profile's own limits exactly;
//! GeniusLocusKit reads the level from the server setting `recall.effort`.
//!
//! Field names serialise column-style (`serde(rename)`), matching the lab's `profile.json`.

mod cross_encoder_effort;
mod cross_encoder_profile_impl;

use serde::{Deserialize, Serialize};

pub use cross_encoder_effort::CrossEncoderEffort;

/// One packaged cross encoder and the limits the rerank stage runs it under.
///
/// `pool`, `head` and `spans` are the MAXIMA the stage accepts: at most
/// `pool` candidates enter the stage, at most the first `head` of them are
/// scored, at most `spans` spans per candidate are paired with the query.
/// The stage clamps a caller's or manifest's value to these; it never
/// raises them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossEncoderProfile {
    /// Packaged identity, e.g. `ms-marco-minilm-l6-cross-v1`. Names the
    /// model directory under `<configuration>/models/<model_id>/`.
    #[serde(rename = "model_id")]
    pub model_id: String,
    /// Weights revision: the full HF revision hash.
    #[serde(rename = "model_version")]
    pub model_version: String,
    /// SHA-256 hex digest of the vendored `vocab.txt`; the factory refuses a
    /// model directory whose vocab hashes differently.
    #[serde(rename = "tokenizer_hash")]
    pub tokenizer_hash: String,
    /// Maximum token sequence of the PAIR (`[CLS] q [SEP] s [SEP]`); the
    /// pair tokenizer truncates longest-first to this.
    #[serde(rename = "max_sequence")]
    pub max_sequence: usize,
    /// Candidates the stage takes from the candidate buffer (the `Low`
    /// effort level's pool).
    pub pool: usize,
    /// Maximum candidates, counted from the front of the pool, that are scored.
    pub head: usize,
    /// Maximum spans per scored candidate paired with the query.
    pub spans: usize,
    /// The lab's reciprocal-rank-fusion constant. The stage blends nothing
    /// (the cross logit is an atomic column); strict transcript recall copies
    /// it into its receipt.
    #[serde(rename = "rrf_k")]
    pub rrf_k: usize,
}
