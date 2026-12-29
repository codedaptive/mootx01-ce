//! `HUNT_BM25_CANDIDATE_K`: BM25 candidate count per probe on the corpus lane.
//! `HUNT_BM25_QUERY_CHAR_LIMIT`: Character cap on the BM25 query built from a probe drawer's
//! content.

/// BM25 candidate count per probe on the corpus lane. Candidate generation is
/// LEXICAL, via the corpus's persistent BM25 inverted index — a contradiction
/// is two statements about the same thing that disagree, "about the same thing"
/// is what BM25 answers cheaply (sub-linear WAND/BMW), and it is the same
/// shared-term similarity the conflict-cue screen keys on. A small K suffices
/// because BM25 ranks the shared-term twin near the top.
pub const HUNT_BM25_CANDIDATE_K: usize = 20;

/// Character cap on the BM25 query built from a probe drawer's content. WAND
/// cost grows with query term count, so querying an entire large body makes the
/// per-probe cost scale with drawer size; candidate generation only needs the
/// probe's topic, which the leading content carries (the full bodies are
/// compared by the conflict-cue screen downstream regardless).
pub const HUNT_BM25_QUERY_CHAR_LIMIT: usize = 240;
