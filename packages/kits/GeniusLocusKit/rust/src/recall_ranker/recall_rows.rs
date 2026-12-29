// RecallRows: the completed signal rows of one recall, and the lane-rank recorders.

use std::collections::HashMap;

/// The completed signal rows of one recall: one slot per candidate, every
/// column scored for every slot. `span` and `cross` are RAW (never min-max
/// normalised here) with `NAN` meaning "not scored"; the other columns are
/// the normalised lane and cold-path columns.
#[derive(Debug, Clone, Default)]
pub struct RecallRows {
    pub ids: Vec<String>,
    pub source_mask: Vec<u16>,
    pub locus: Vec<f32>,
    pub bm25: Vec<f32>,
    pub vector: Vec<f32>,
    pub dense: Vec<f32>,
    pub span: Vec<f32>,
    pub cross: Vec<f32>,
    pub field_fit: Vec<f32>,
    pub co_occurrence: Vec<f32>,
    pub temporal: Vec<f32>,
    pub graph: Vec<f32>,
    pub preference: Vec<f32>,
    pub final_score: Vec<f32>,
    /// Each lane's 1-based rank per slot keyed by `LANE_RANK_KEYS`; 0 when
    /// the lane did not list the slot.
    pub lane_rank: HashMap<String, Vec<usize>>,
    /// Developer mode: every column step 6 min-max scales, as it stood
    /// before the scaling, keyed by the signal log's column names
    /// (`MAGNITUDE_KEYS`), for the log's `magnitudes` object. Empty on the
    /// hybrid and corpus-only rows, which step 6 never scales.
    #[cfg(feature = "developer")]
    pub magnitudes: HashMap<String, Vec<f32>>,
}

impl RecallRows {
    /// Rows with every column zero (encoder columns not scored) for `ids`.
    pub fn new(ids: Vec<String>) -> Self {
        let n = ids.len();
        RecallRows {
            ids,
            source_mask: vec![0; n],
            locus: vec![0.0; n],
            bm25: vec![0.0; n],
            vector: vec![0.0; n],
            dense: vec![0.0; n],
            span: vec![f32::NAN; n],
            cross: vec![f32::NAN; n],
            field_fit: vec![0.0; n],
            co_occurrence: vec![0.0; n],
            temporal: vec![0.0; n],
            graph: vec![0.0; n],
            preference: vec![0.0; n],
            final_score: vec![0.0; n],
            lane_rank: HashMap::new(),
            #[cfg(feature = "developer")]
            magnitudes: HashMap::new(),
        }
    }

    /// The number of slots.
    pub fn count(&self) -> usize { self.ids.len() }

    /// Record one lane's 1-based ranks from a per-id map (0-based positions
    /// or 1-based ranks as the caller states through `one_based`).
    pub fn record_lane(&mut self, lane: &str, position_by_id: &HashMap<String, usize>, one_based: bool) {
        let ranks: Vec<usize> = self.ids.iter().map(|id| {
            position_by_id.get(id).map_or(0, |p| if one_based { *p } else { p + 1 })
        }).collect();
        self.lane_rank.insert(lane.to_string(), ranks);
    }

    /// Record one lane's order over the buffer from a per-slot score (higher
    /// first, ties by id ascending so the order is reproducible): rank 1 for the best
    /// scored slot, 0 for slots without a score (NaN).
    pub fn record_lane_order(&mut self, lane: &str, scores: &[f32]) {
        let n = self.count();
        let mut scored: Vec<usize> = (0..n).filter(|i| !scores[*i].is_nan()).collect();
        scored.sort_by(|a, b| {
            scores[*b].partial_cmp(&scores[*a]).unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| self.ids[*a].cmp(&self.ids[*b]))
        });
        let mut ranks = vec![0usize; n];
        for (position, idx) in scored.iter().enumerate() { ranks[*idx] = position + 1; }
        self.lane_rank.insert(lane.to_string(), ranks);
    }
}
