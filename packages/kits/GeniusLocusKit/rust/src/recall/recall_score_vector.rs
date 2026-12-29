// RecallScoreVector: the per-hit score decomposition across evidence lanes.

/// Per-hit score decomposition across all evidence lanes.
///
/// Fields not populated by the active lane are 0.0. The locusOnly lane
/// sets `locus` to 1.0 for every returned hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecallScoreVector {
    /// Score contribution from the LocusKit bitmap lane.
    pub locus: f32,
    /// Score contribution from BM25 keyword matching (CorpusKit lane).
    pub bm25: f32,
    /// Score contribution from Hamming-distance vector matching.
    pub vector: f32,
    /// Score contribution from the matrix field-fit signal (shared field values).
    pub field_fit: f32,
    /// Score contribution from matrix co-occurrence signal.
    pub co_occurrence: f32,
    /// Score contribution from matrix temporal decay signal.
    pub temporal: f32,
    /// Score contribution from graph coherence signal.
    pub graph: f32,
    /// Score contribution from learned-preference (Bradley-Terry) signal.
    pub preference: f32,
    /// Redundancy penalty subtracted during MMR deduplication.
    pub redundancy_penalty: f32,
    /// Final combined score after all lane contributions and deduplication.
    pub final_score: f32,
    /// Normalized cosine similarity from the DENSE FLOAT lane (Lane D), in
    /// `[0, 1]`. The TRUE float-embedding signal: cosine over the pooled
    /// vector, stored as `(cosine + 1) / 2` so 1.0 = identical direction and
    /// the convention matches every other `[0, 1]` column. 0 for hits not from
    /// the dense lane. RRF fusion is rank-based and never reads this magnitude.
    pub dense: f32,
    /// The Arctic span encoder's best span cosine for this row, scored over
    /// every candidate in the unionBest buffer and fused into no other
    /// column; `NAN` when not scored.
    pub span: f32,
    /// The MiniLM cross-encoder's best pair logit for this row, scored over
    /// the buffer under the manifest pool bound and fused into no other
    /// column; `NAN` when not scored.
    pub cross: f32,
}

impl RecallScoreVector {
    /// Pure locus-lane hit at full confidence. All non-locus fields are 0.0;
    /// `final_score` equals the supplied `value`.
    pub fn locus(value: f32) -> Self {
        Self {
            locus: value,
            bm25: 0.0,
            vector: 0.0,
            field_fit: 0.0,
            co_occurrence: 0.0,
            temporal: 0.0,
            graph: 0.0,
            preference: 0.0,
            redundancy_penalty: 0.0,
            final_score: value,
            dense: 0.0,
            span: f32::NAN,
            cross: f32::NAN,
        }
    }

    /// Zero score vector. All fields 0.0.
    pub const ZERO: Self = Self {
        locus: 0.0,
        bm25: 0.0,
        vector: 0.0,
        field_fit: 0.0,
        co_occurrence: 0.0,
        temporal: 0.0,
        graph: 0.0,
        preference: 0.0,
        redundancy_penalty: 0.0,
        final_score: 0.0,
        dense: 0.0,
        span: f32::NAN,
        cross: f32::NAN,
    };
}
