use super::{BM25Parameters, BM25Weighting};

impl BM25Weighting {
    pub fn impact_bound(max_tf: u32, min_doc_length: u32, idf: f64, avgdl: f64, parameters: BM25Parameters) -> i32 {
        Self::impact(max_tf, min_doc_length, idf, avgdl, parameters).saturating_add(1)
    }
}
