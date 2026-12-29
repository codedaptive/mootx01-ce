// RecallWeights: per-lane weights for the scored recall combiner.

use crate::recall::RecallUnionProfile;

/// Per-lane weights for the scored recall combiner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecallWeights {
    /// Weight for the LocusKit bitmap lane.
    pub locus: f32,
    /// Weight for the BM25 keyword lane (CorpusKit).
    pub bm25: f32,
    /// Weight for the vector similarity lane.
    pub vector: f32,
    /// Weight for the span column (the span encoder's best span cosine per
    /// candidate, min-max normalised over the pool by the Ranker).
    pub span: f32,
    /// Weight for the cross column (the pair classifier's best logit per
    /// candidate, normalised likewise); absent, its slice redistributed, on
    /// every recall that did not score it.
    pub cross: f32,
    /// Weight for the matrix (co-occurrence / temporal) lane.
    pub matrix: f32,
    /// Weight for the matrix field-fit signal (shared field values).
    pub field_fit: f32,
    /// Weight for the diversity / redundancy-penalty term.
    pub diversity: f32,
    /// Weight for the graph coherence signal.
    pub graph: f32,
}

impl RecallWeights {
    /// Uniform weights — the primary lanes (locus, bm25, vector, span, cross,
    /// matrix) contribute equally at 0.25.
    ///
    /// `field_fit`, `diversity`, and `graph` are 0.0.
    pub const UNIFORM: Self = Self {
        locus: 0.25,
        bm25: 0.25,
        vector: 0.25,
        span: 0.25,
        cross: 0.25,
        matrix: 0.25,
        field_fit: 0.0,
        diversity: 0.0,
        graph: 0.0,
    };

    /// Compute adaptive weights from a query sketch and union profile.
    ///
    /// Base weights: locus=0.2, bm25=0.2, vector=0.2, span=0.2, cross=0.2,
    /// matrix=0.1, fieldFit=0.1, diversity=0.1, graph=0.1. Additive bonuses
    /// applied then normalised to sum 1.0:
    ///   - bitmap predicates non-empty: +0.1 to locus and field_fit.
    ///   - query text present: +0.1 to bm25, vector, span and cross; locus is set to 0.
    ///   - redundancy > 0.5: +0.15 to diversity.
    ///   - signal_agreement > 0.6: +0.1 to graph.
    ///
    /// Parameters:
    ///   - has_bitmap_predicates: true when the recall frame has non-empty filter chain.
    ///   - has_query_text: true when the request carries a non-empty query_text.
    ///   - profile: The union profile computed over the merged candidate buffer.
    pub fn adaptive(
        has_bitmap_predicates: bool,
        has_query_text: bool,
        profile: &RecallUnionProfile,
    ) -> Self {
        let mut locus_w: f32   = 0.2;
        let mut bm25_w: f32    = 0.2;
        let mut vector_w: f32  = 0.2;
        // The span and cross columns mirror the vector lane's base and text
        // bonus; they divide by the seven-weight total below so every existing
        // weight (and the MMR λ read from `diversity`) is unchanged. Starting
        // values for the formula research.
        let mut span_w: f32    = 0.2;
        let mut cross_w: f32   = 0.2;
        let matrix_w: f32      = 0.1;
        let mut field_fit_w: f32 = 0.1;
        let mut diversity_w: f32 = 0.1;
        let mut graph_w: f32   = 0.1;

        // Structural filter bonus.
        if has_bitmap_predicates {
            locus_w    += 0.1;
            field_fit_w += 0.1;
        }
        // Free-text bonus.
        if has_query_text {
            bm25_w   += 0.1;
            vector_w += 0.1;
            span_w   += 0.1;
            cross_w  += 0.1;
            // A question removes the locus lane from the score entirely: time
            // is never a weight (ruling 2026-09-28).
            locus_w = 0.0;
        }
        // Redundancy bonus.
        if profile.redundancy > 0.5 {
            diversity_w += 0.15;
        }
        // Signal agreement bonus.
        if profile.signal_agreement > 0.6 {
            graph_w += 0.1;
        }

        // Normalise the seven weights to sum ≈ 1.0; span and cross divide by
        // the same total.
        let total = locus_w + bm25_w + vector_w + matrix_w + field_fit_w + diversity_w + graph_w;
        let norm = if total > 0.0 { total } else { 1.0 };
        Self {
            locus:     locus_w     / norm,
            bm25:      bm25_w      / norm,
            vector:    vector_w    / norm,
            span:      span_w      / norm,
            cross:     cross_w     / norm,
            matrix:    matrix_w    / norm,
            field_fit: field_fit_w / norm,
            diversity: diversity_w / norm,
            graph:     graph_w     / norm,
        }
    }
}
