// RecallShape::preset_description: the one-line text for each named preset.

use super::RecallShape;

impl RecallShape {
    /// A one-line, human-readable description of what a preset emphasises — the
    /// text the ARIA tool surfaces when it lists the roster. Returns `""` for an
    /// unknown name (not in `PRESET_NAMES`).
    pub fn preset_description(name: &str) -> &'static str {
        match name {
            "balanced" => "Uniform fusion — every lane votes equally. The unsteered default.",
            "precise" => "Exactness — amplify keyword (bm25) + dense consensus (+ field-coding when the dense families are compiled in) over a narrow frontier.",
            "conceptual" => "Concepts over keywords — amplify the distributional dense lanes (RI and LSA), damp bm25.",
            "broad" => "Cast wide — forward every retrieval lane and widen the candidate frontier to the ceiling.",
            "lexical" => "Keyword/field only — amplify bm25 (+ fdc when compiled in), exclude the dense and Hamming vector lanes.",
            "jaccard" => "Jaccard binary metric — the engram lanes score set-overlap/union instead of Hamming distance; length-normalized similarity.",
            "float-l2" => "L2 float metric — the dense float embedding lane scores Euclidean L2 distance instead of cosine; useful when absolute vector magnitude differences matter.",
            "float-dot" => "Dot-product float metric — the dense float embedding lane scores negative dot product instead of cosine; useful for embeddings trained with a dot-product objective.",
            "matrix_decayed" => "Decayed matrix signals — the co-occurrence and temporal matrix columns read the §8.13 exp-decayed projections (recent evidence outweighs stale) instead of raw counts.",
            "not_lexical" => "Suppress the literal lanes — exclude bm25 (+ fdc when compiled in) so distributional and structural signals decide.",
            "associative" => "Loose association — amplify the RI (+ NMF when compiled in) distributional lanes over a wide frontier.",
            "consensus" => "Dense consensus — forward every per-signal dense lane over a narrow frontier; where the embedding models agree.",
            "ri_forward" => "Isolate Random-Indexing — amplify the RI dense lane, exclude the other distributional signals.",
            "lsa_forward" => "Isolate LSA — amplify the LSA dense lane, exclude the other distributional signals.",
            "fast" => "Cheapest vote — keep only the 256-bit Hamming lane, skip the float-dense cosine pass.",
            "structural" => "Structure-led — amplify the LocusKit bitmap lane so filed structure drives ranking.",
            "temporal" => "Time-led — amplify the temporal-relevance column (matrixAware scoring only).",
            "connection" => "Connection-led — amplify the connection-graph column (matrixAware scoring only).",
            "field" => "Field-led — amplify the co-occurrence column (matrixAware scoring only).",
            "preference" => "Preference-led — amplify the learned-preference column (matrixAware scoring only).",
            "anti_redundant" => "Diversity — suppress BM25/Hamming (-0.5) so lexical near-duplicates cannot dominate, invert FDC to farthest when the dense families are compiled in; narrow frontier to 64.",
            "anti_redundant_ri" => "Diversity (RI space) — invert the RI dense lane to farthest + suppress BM25/Hamming (-0.5); narrow frontier to 64. Targets distributional diversity in the random-indexing semantic space.",
            "anti_redundant_lsa" => "Diversity (LSA space) — invert the LSA dense lane to farthest + suppress BM25/Hamming (-0.5); narrow frontier to 64. Targets distributional diversity in the latent-semantic space.",
            "session_hybrid" => "Session-granularity — hybridRecall scoredLane + bounded temporal-window boost + speaker-aware weighting; amplify bm25 + dense + temporal.",
            "temporal_connection" => "Recent + co-filed — amplify temporal (recency) + coOccurrence (shared filing neighbourhood) together; matrixAware scoring only.",
            "field_preference" => "Filed + preferred — amplify fieldFit (FDC facet match) + preference (learned user preference) together; matrixAware scoring only.",
            "no_locus" => "Ablation — exclude the locus (bitmap recency-rank) column and redistribute its budget; matrixAware scoring only.",
            "no_field_fit" => "Ablation — exclude the fieldFit column and redistribute its budget; matrixAware scoring only.",
            "no_matrix" => "Ablation — exclude the coOccurrence + temporal matrix columns and redistribute their budget; matrixAware scoring only.",
            "no_graph" => "Ablation — exclude the graph column and redistribute its budget; matrixAware scoring only.",
            "no_preference" => "Ablation — exclude the preference column and redistribute its budget; matrixAware scoring only.",
            "no_agreement" => "Ablation — drop the fixed signal-agreement bonus; matrixAware scoring only.",
            "no_bm25" => "Ablation — exclude the BM25 column and redistribute its budget; candidates from the lexical lane still enter the pool; matrixAware scoring only.",
            "no_vector" => "Ablation — exclude the vector column (Hamming + dense) and redistribute its budget; candidates from the excluded lane still enter the pool; matrixAware scoring only. The vector column is already out by default, so this names the default explicitly.",
            "no_encoder" => "Ablation — leave the span column unscored; the lexical lane enters the pool in BM25 order. Fuses identically to no_vector.",
            _ => "",
        }
    }
}
