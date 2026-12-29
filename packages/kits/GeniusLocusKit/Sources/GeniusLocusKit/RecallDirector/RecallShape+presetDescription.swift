extension RecallShape {
    /// A one-line, human-readable description of what a preset emphasises — the
    /// text the ARIA tool surfaces when it lists the roster. Each line names the
    /// signals the preset forwards/zeroes/inverts so an AI can pick a preset by
    /// intent. Returns an empty string for an unknown name (not in `presetNames`).
    ///
    /// - Parameter name: a preset name from `presetNames`.
    /// - Returns: the description, or `""` for an unknown name.
    public static func presetDescription(_ name: String) -> String {
        switch name {
        case "balanced":
            return "Uniform fusion — every lane votes equally. The unsteered default."
        case "precise":
            return "Exactness — amplify keyword (bm25) + dense consensus (+ field-coding when the dense families are compiled in) over a narrow frontier."
        case "conceptual":
            return "Concepts over keywords — amplify the distributional dense lanes (RI and LSA), damp bm25."
        case "broad":
            return "Cast wide — forward every retrieval lane and widen the candidate frontier to the ceiling."
        case "lexical":
            return "Keyword/field only — amplify bm25 (+ fdc when compiled in), exclude the dense and Hamming vector lanes."
        case "jaccard":
            return "Jaccard binary metric — the engram lanes score set-overlap/union instead of Hamming distance; length-normalized similarity."
        case "float-l2":
            return "L2 float metric — the whole-record float lane scores Euclidean L2 distance instead of cosine; useful when absolute vector magnitude differences matter."
        case "float-dot":
            return "Dot-product float metric — the whole-record float lane scores negative dot product instead of cosine; useful for embeddings trained with a dot-product objective."
        case "matrix_decayed":
            return "Decayed matrix signals — the co-occurrence and temporal matrix columns read the §8.13 exp-decayed projections (recent evidence outweighs stale) instead of raw counts."
        case "not_lexical":
            return "Suppress the literal lanes — exclude bm25 (+ fdc when compiled in) so distributional and structural signals decide."
        case "associative":
            return "Loose association — amplify the RI (+ NMF when compiled in) distributional lanes over a wide frontier."
        case "consensus":
            return "Dense consensus — forward every per-signal dense lane over a narrow frontier; where the embedding models agree."
        case "ri_forward":
            return "Isolate Random-Indexing — amplify the RI dense lane, exclude the other distributional signals."
        case "lsa_forward":
            return "Isolate LSA — amplify the LSA dense lane, exclude the other distributional signals."
        case "fast":
            return "Cheapest vote — keep only the 256-bit Hamming lane, skip the float-dense cosine pass."
        case "structural":
            return "Structure-led — amplify the LocusKit bitmap lane so filed structure drives ranking."
        case "temporal":
            return "Time-led — amplify the temporal-relevance column (matrixAware scoring only)."
        case "connection":
            return "Connection-led — amplify the connection-graph column (matrixAware scoring only)."
        case "field":
            return "Field-led — amplify the co-occurrence column (matrixAware scoring only)."
        case "preference":
            return "Preference-led — amplify the learned-preference column (matrixAware scoring only)."
        case "anti_redundant":
            return "Diversity — suppress BM25/Hamming (-0.5) so lexical near-duplicates cannot dominate, invert FDC to farthest when the dense families are compiled in; narrow frontier to 64."
        case "anti_redundant_ri":
            return "Diversity (RI space) — invert the RI dense lane to farthest + suppress BM25/Hamming (-0.5); narrow frontier to 64. Targets distributional diversity in the random-indexing semantic space."
        case "anti_redundant_lsa":
            return "Diversity (LSA space) — invert the LSA dense lane to farthest + suppress BM25/Hamming (-0.5); narrow frontier to 64. Targets distributional diversity in the latent-semantic space."
        case "session_hybrid":
            return "Session-granularity — hybridRecall scoredLane + bounded temporal-window boost + speaker-aware weighting; amplify bm25 + dense + temporal."
        case "temporal_connection":
            return "Recent + co-filed — amplify temporal (recency) + coOccurrence (shared filing neighbourhood) together; matrixAware scoring only."
        case "field_preference":
            return "Filed + preferred — amplify fieldFit (FDC facet match) + preference (learned user preference) together; matrixAware scoring only."
        case "no_locus":
            return "Ablation — exclude the locus (bitmap recency-rank) column and redistribute its budget; matrixAware scoring only."
        case "no_field_fit":
            return "Ablation — exclude the fieldFit column and redistribute its budget; matrixAware scoring only."
        case "no_matrix":
            return "Ablation — exclude the coOccurrence + temporal matrix columns and redistribute their budget; matrixAware scoring only."
        case "no_graph":
            return "Ablation — exclude the graph column and redistribute its budget; matrixAware scoring only."
        case "no_preference":
            return "Ablation — exclude the preference column and redistribute its budget; matrixAware scoring only."
        case "no_agreement":
            return "Ablation — drop the fixed signal-agreement bonus; matrixAware scoring only."
        case "no_bm25":
            return "Ablation — exclude the BM25 column and redistribute its budget; candidates from the lexical lane still enter the pool; matrixAware scoring only."
        case "no_vector":
            return "Ablation — exclude the vector column (Hamming + dense) and redistribute its budget; candidates from the excluded lane still enter the pool; matrixAware scoring only. The vector column is already out by default, so this names the default explicitly."
        case "no_encoder":
            return "Ablation — leave the span column unscored; the lexical lane enters the pool in BM25 order. Fuses identically to no_vector."
        default:
            return ""
        }
    }
}
