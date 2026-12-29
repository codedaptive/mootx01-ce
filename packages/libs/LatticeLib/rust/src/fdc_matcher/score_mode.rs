// fdc_matcher/score_mode.rs — ScoreMode, the Step-4 and Step-5 scoring mode.

/// Scoring mode applied to both the Step-4 argmax and the Step-5 descent
/// ranking.
///
/// The descent cutoff (`stop_threshold`) is always compared against the RAW
/// integer overlap regardless of mode — only the ranking of candidates that
/// clear the cutoff uses `score()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScoreMode {
    /// Σ bag[t] over the overlap. Integral and order-independent.
    Raw,
    /// Σ bag[t]·idf(t) over the overlap. IDF-weighted: distinctive terms
    /// (few signatures) contribute more than common terms.
    Idf,
    /// (Σ bag[t]) / sqrt(|sig|). Penalizes big signatures.
    Cosine,
    /// (Σ bag[t]·idf(t)) / sqrt(Σ_{t∈sig} idf(t)²). Combined IDF + signature
    /// L2 normalization.
    IdfCosine,
}
