use crate::{BM25Parameters, BM25Weighting};

#[derive(Debug, Clone, Copy)]
pub(crate) struct BM25TermScorer<'a> {
    pub(crate) idf: f64,
    pub(crate) avgdl: f64,
    pub(crate) parameters: BM25Parameters,
    pub(crate) lengths: &'a [i32],
    pub(crate) block_min_dl: &'a [i32],
}

impl BM25TermScorer<'_> {
    pub(crate) fn bound(self, tf: i32, dl: i32) -> i32 {
        BM25Weighting::impact_bound(tf as u32, dl as u32, self.idf, self.avgdl, self.parameters)
    }
}
