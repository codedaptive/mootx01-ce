use super::{BM25Parameters, BM25Weighting};

impl BM25Weighting {
    pub(crate) fn bounds_are_exact(p: BM25Parameters) -> bool {
        p.k1.is_finite() && p.k1 >= 0.0 && (0.0..=1.0).contains(&p.b)
    }
}
