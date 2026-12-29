use super::BM25ResidentIndex;
use crate::{Algorithm, BM25Parameters, BM25Weighting, SparseHit, QUANT_SCALE};
use std::collections::HashSet;

impl BM25ResidentIndex {
    pub(super) fn rank(&self, query: &[String], k: usize, p: BM25Parameters, algorithm: Option<Algorithm>,
        allowed: &dyn Fn(&str) -> bool) -> Vec<SparseHit> {
        if self.num_docs == 0 || k == 0 { return Vec::new(); }
        let avgdl = self.total_length as f64 / self.num_docs as f64;
        let mut seen = HashSet::new();
        let terms: Vec<_> = query.iter().filter(|term| seen.insert(term.as_str())).filter_map(|term| {
            let df = self.document_frequency(term);
            (df != 0).then(|| (term.as_str(), BM25Weighting::idf(self.num_docs, df)))
        }).collect();
        let ids = &self.main.item_ids;
        let main = self.main.top_k(&terms, avgdl, p, k, algorithm, |o| {
            self.live(o as usize) && allowed(&ids[o as usize])
        });
        let mut ranked: Vec<_> = main.into_iter().map(|(o, score)| (ids[o as usize].as_str(), score))
            .chain(self.overlay.scan(&terms, avgdl, p, allowed)).collect();
        ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().filter(|&(_, score)| score > 0).take(k).map(|(id, score)| {
            SparseHit::new(id, score as f32 / QUANT_SCALE as f32)
        }).collect()
    }
}
