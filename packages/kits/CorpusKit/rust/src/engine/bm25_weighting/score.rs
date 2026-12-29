use super::{quantize_impact, BM25Parameters, BM25Weighting};

impl BM25Weighting {
    pub(super) fn score(tf: f64, dl: f64, idf: f64, avgdl: f64, p: BM25Parameters) -> i32 {
        let denom = tf + p.k1 * (1.0 - p.b + p.b * dl / if avgdl < 1.0 { 1.0 } else { avgdl });
        let guarded = if denom < 0.0001 { 0.0001 } else { denom };
        quantize_impact(idf * (tf * (p.k1 + 1.0)) / guarded)
    }
}
