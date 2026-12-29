// RecallShape::preset: the named preset roster resolved to signed-weight shapes.
// Over 150 lines: `preset` is one `match` expression, and cutting it would change
// its code, not only move it.

use std::collections::HashMap;
use std::collections::HashSet;

use super::RecallShape;

impl RecallShape {
    /// Resolve a named preset to its documented signed-weight shape.
    ///
    /// Returns the shape for a known preset name, or `None` when the name is not
    /// in `PRESET_NAMES`. `"balanced"` deliberately resolves to `None` too — the
    /// uniform, unsteered fusion is the absence of a shape, so a `None` return for
    /// `"balanced"` and for an unknown name are the SAME thing at the call site
    /// (run recall with no steering). Callers that must distinguish check
    /// `PRESET_NAMES.contains(&name)` first.
    ///
    /// The weights are SENSIBLE, DEFENSIBLE starting points the optimizer tunes
    /// later — NOT canon. A preset's contract is its DIRECTION (which lanes it
    /// forwards/zeroes/suppresses/inverts and how it bounds the frontier), not
    /// the literal float. Every key a preset sets is a key the coordinator reads,
    /// so no preset is a silent no-op.
    ///
    /// Leave-one-out is reachable WITHOUT a dedicated preset: take a forward shape
    /// and zero one `dense:<model_id>` lane to ablate that distributional signal.
    pub fn preset(name: &str) -> Option<RecallShape> {
        // Helper: build a shape from (key, weight) pairs + optional frontier.
        fn shape(pairs: &[(&str, f32)], frontier_k: Option<usize>) -> RecallShape {
            let mut weights = HashMap::new();
            for (k, w) in pairs {
                weights.insert((*k).to_string(), *w);
            }
            RecallShape::new(weights, frontier_k)
        }

        match name {
            // Uniform fusion: the absence of steering. None ⇒ every lane at 1.0.
            "balanced" => None,

            // Exactness: amplify keyword (bm25) + field-coding (fdc), forward the
            // dense consensus, NARROW the frontier so suppression reshapes a tight
            // high-precision pool. The "find the exact answer" shape.
            "precise" => {
                // `mut` is used only when the dark families are compiled in.
                #[allow(unused_mut)]
                let mut pairs: Vec<(&str, f32)> = vec![("bm25", 1.5), ("dense", 1.2)];
                Some(shape(&pairs, Some(Self::FRONTIER_K_FLOOR)))
            }

            // Concepts over keywords: amplify the distributional dense lanes and
            // damp the literal keyword lane.
            "conceptual" => {
                let mut pairs: Vec<(&str, f32)> =
                    Self::DENSE_SIGNALS.iter().map(|k| (*k, 1.5)).collect();
                pairs.push(("bm25", 0.5));
                Some(shape(&pairs, None))
            }

            // Cast wide: forward every retrieval lane above neutral and WIDEN the
            // frontier to the ceiling. The "don't miss anything" shape.
            "broad" => Some(shape(
                &[
                    ("locus", 1.3),
                    ("bm25", 1.3),
                    ("hamming", 1.3),
                    ("dense", 1.3),
                ],
                Some(Self::FRONTIER_K_CEILING),
            )),

            // Keyword/field only: amplify bm25 + fdc, ZERO the vector lanes.
            "lexical" => {
                // `mut` is used only when the dark families are compiled in.
                #[allow(unused_mut)]
                let mut pairs: Vec<(&str, f32)> = vec![("bm25", 1.5), ("dense", 0.0), ("hamming", 0.0)];
                Some(shape(&pairs, None))
            }

            // Binary-lane metric swap: identical fusion, but the
            // engram lanes score Jaccard set-overlap instead of Hamming.
            "jaccard" => Some(
                shape(&[], None).with_binary_metric("jaccard")
            ),

            // Float-lane metric presets: identical fusion to balanced, but the
            // dense float embedding lane uses L2 or dot-product distance instead
            // of the default cosine. Only the distance function changes; all lane
            // weights remain neutral.
            "float-l2" => Some(
                shape(&[], None).with_float_metric("l2")
            ),

            // Negative dot product (−Σaᵢbᵢ) as the float-lane distance. Useful
            // for embeddings trained with a dot-product objective.
            "float-dot" => Some(
                shape(&[], None).with_float_metric("dot")
            ),

            // matrixAware O/T signals read the §8.13 exp-decayed projections
            // instead of the counts.
            "matrix_decayed" => Some(shape(&[], None).with_matrix_weighting("decayed")),

            // Suppress the literal lanes: ZERO bm25 + fdc. Complement of lexical.
            "not_lexical" => {
                // `mut` is used only when the dark families are compiled in.
                #[allow(unused_mut)]
                let mut pairs: Vec<(&str, f32)> = vec![("bm25", 0.0)];
                Some(shape(&pairs, None))
            }

            // Loose association: amplify the RI dense lane and widen the frontier.
            "associative" => {
                // `mut` is used only when the dark families are compiled in.
                #[allow(unused_mut)]
                let mut pairs: Vec<(&str, f32)> = vec![(Self::DENSE_RANDOM_INDEXING, 1.5)];
                Some(shape(&pairs, Some(Self::FRONTIER_K_CEILING)))
            }

            // Dense consensus: forward EVERY per-signal dense lane at full
            // strength and narrow the frontier. "Where the embedding models agree."
            "consensus" => {
                // `mut` is used only when the dark families are compiled in.
                #[allow(unused_mut)]
                let mut pairs: Vec<(&str, f32)> =
                    Self::DENSE_SIGNALS.iter().map(|k| (*k, 1.0)).collect();
                Some(shape(&pairs, Some(Self::FRONTIER_K_FLOOR)))
            }

            // Single-signal forwarding: amplify ONE dense lane, ZERO its siblings.
            "ri_forward" => Some(single_dense_forward(Self::DENSE_RANDOM_INDEXING)),
            "lsa_forward" => Some(single_dense_forward(Self::DENSE_LSA)),

            // Cheapest vote: keep ONLY the 256-bit Hamming lane, ZERO float-dense.
            "fast" => Some(shape(&[("hamming", 1.5), ("dense", 0.0)], None)),

            // Structure-led: amplify the LocusKit bitmap lane.
            "structural" => Some(shape(&[("locus", 1.5)], None)),

            // Time-led: amplify the temporal column (matrixAware-only).
            "temporal" => Some(shape(&[("temporal", 1.5)], None)),

            // Connection-led: amplify the connection-graph column (matrixAware-only).
            "connection" => Some(shape(&[("graph", 1.5)], None)),

            // Field-led: amplify the co-occurrence column (matrixAware-only).
            "field" => Some(shape(&[("coOccurrence", 1.5)], None)),

            // Preference-led: amplify the learned-preference column (matrixAware-only).
            "preference" => Some(shape(&[("preference", 1.5)], None)),

            // Diversity: invert the FDC dense lane to FARTHEST (anti-similarity) +
            // suppress BM25/Hamming (-0.5) so lexical near-duplicates cannot dominate
            // the fused ranking. Frontier narrowed to the floor (64) to avoid hauling
            // a wide pool of duplicates. With the dense families dark there is no FDC
            // lane to invert: the preset keeps the suppression and the narrow frontier;
            // `anti_redundant_ri` is the inversion that stays live.
            "anti_redundant" => Some(shape(
                &[("bm25", -0.5), ("hamming", -0.5)],
                Some(Self::FRONTIER_K_FLOOR),
            )),

            // Session-granularity hybrid recall: amplify bm25 (keyword match for
            // conversation fragments), dense (semantic similarity within the session
            // context), and temporal (recency within the session window). The
            // CognitionKit ShapedRecall recipe special-cases this name to route
            // through the hybridRecall scoredLane seam with post-processing boosts
            // (temporal window + speaker-aware weighting).
            "session_hybrid" => Some(shape(
                &[("bm25", 1.3), ("dense", 1.2), ("temporal", 1.2)],
                None,
            )),

            // Per-signal anti-similarity: same suppression shape as anti_redundant
            // (bm25/hamming at -0.5, frontier narrowed to the floor) but inverts
            // the RI or LSA dense lane to FARTHEST. Each variant targets
            // diversity in the corresponding distributional semantic space.
            "anti_redundant_ri" => {
                let mut anti = HashSet::new();
                anti.insert(Self::DENSE_RANDOM_INDEXING.to_string());
                let s = shape(
                    &[("bm25", -0.5), ("hamming", -0.5)],
                    Some(Self::FRONTIER_K_FLOOR),
                );
                Some(s.with_anti_similar_lanes(anti))
            }

            "anti_redundant_lsa" => {
                let mut anti = HashSet::new();
                anti.insert(Self::DENSE_LSA.to_string());
                let s = shape(
                    &[("bm25", -0.5), ("hamming", -0.5)],
                    Some(Self::FRONTIER_K_FLOOR),
                );
                Some(s.with_anti_similar_lanes(anti))
            }


            // Multi-column matrix presets: amplify two matrixAware columns together.
            // These are no-ops under .raw/.rrf (the matrix columns are dark there).

            // Temporal + co-occurrence: surfaces memories that are BOTH recently
            // relevant AND frequently filed together with the query's neighbourhood.
            "temporal_connection" => Some(shape(
                &[("temporal", 1.5), ("coOccurrence", 1.5)],
                None,
            )),

            // Field-fit + preference: surfaces memories that BOTH match the query's
            // filing facets AND have been historically favoured by the user.
            "field_preference" => Some(shape(
                &[("fieldFit", 1.5), ("preference", 1.5)],
                None,
            )),

            // Column-exclusion presets (COL-1): one `signal:*` key at 0 each; the
            // excluded column's budget is redistributed (RecallSignalBudget).
            "no_locus" => Some(shape(&[(Self::SIGNAL_LOCUS, 0.0)], None)),
            "no_field_fit" => Some(shape(&[(Self::SIGNAL_FIELD_FIT, 0.0)], None)),
            "no_matrix" => Some(shape(&[(Self::SIGNAL_MATRIX, 0.0)], None)),
            "no_graph" => Some(shape(&[(Self::SIGNAL_GRAPH, 0.0)], None)),
            "no_preference" => Some(shape(&[(Self::SIGNAL_PREFERENCE, 0.0)], None)),
            "no_agreement" => Some(shape(&[(Self::SIGNAL_AGREEMENT, 0.0)], None)),
            "no_bm25" => Some(shape(&[(Self::SIGNAL_BM25, 0.0)], None)),
            "no_vector" => Some(shape(&[(Self::SIGNAL_VECTOR, 0.0)], None)),
            // Span rerank ablation (sheet §8): the stage is skipped and the
            // lexical list enters the pool in BM25 order. No budget slice.
            "no_encoder" => Some(shape(&[(Self::SIGNAL_ENCODER, 0.0)], None)),

            _ => None,
        }
    }
}

/// A shape that forwards exactly one dense lane and zeroes the other
/// distributional siblings — the `*_forward` preset body.
fn single_dense_forward(forward_key: &str) -> RecallShape {
    let mut weights = HashMap::new();
    for key in RecallShape::DENSE_SIGNALS {
        weights.insert(
            key.to_string(),
            if key == forward_key { 1.5 } else { 0.0 },
        );
    }
    RecallShape::new(weights, None)
}
