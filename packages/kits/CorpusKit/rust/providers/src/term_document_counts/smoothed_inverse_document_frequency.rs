// MARK: - Smoothed inverse document frequency

/// The one IDF weighting shared by every distributional provider:
///
/// ```text
/// idf(t) = max(0, ln((N + 1) / (df(t) + 1)))
/// ```
///
/// Add-1 smoothing on both sides keeps the ratio finite for df = 0 (an
/// unseen term is informative, not undefined) and drives a term that
/// appears in every document to exactly 0. Natural log on f32, so
/// `f32::ln` and Swift's `log` (logf) produce identical bits — the LSA
/// canonical vectors pin this.
pub fn smoothed_inverse_document_frequency(df: usize, n: usize) -> f32 {
    (((n + 1) as f32) / ((df + 1) as f32)).ln().max(0.0)
}
