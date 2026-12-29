use super::{BM25Parameters, BM25Weighting};

impl BM25Weighting {
    pub fn impact(tf: u32, doc_length: u32, idf: f64, avgdl: f64, parameters: BM25Parameters) -> i32 {
        Self::score(f64::from(tf), f64::from(doc_length), idf, avgdl, parameters)
    }
}
