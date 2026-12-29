// packager/glk_results_packager/lane_signals.rs — the lane-agreement (m2) and
// span-cosine-spread (m3) computations over span-scored hits.

/// Lane-agreement margin (m2): 1 - footrule/maximum, where footrule is the
/// Spearman footrule distance between the lexical order (bm25_rank ascending)
/// and the span order (cosine descending, ties by bm25_rank ascending) of the
/// scored span hits; maximum = (n * n) / 2 (integer division). Returns 1.0
/// when n == 1, 0.0 when n == 0. f64 arithmetic from f32 cosines.
pub(super) fn span_rerank_agreement(scored: &[&crate::span_rerank::SpanRerankHit]) -> f64 {
    let n = scored.len();
    if n == 0 {
        return 0.0;
    }
    if n == 1 {
        return 1.0;
    }

    // Lexical order: sort by bm25_rank ascending.
    let mut lexical: Vec<&crate::span_rerank::SpanRerankHit> = scored.to_vec();
    lexical.sort_by_key(|h| h.bm25_rank);

    // Span order: sort by cosine descending, ties by bm25_rank ascending.
    let mut span: Vec<&crate::span_rerank::SpanRerankHit> = scored.to_vec();
    span.sort_by(|a, b| {
        b.cosine
            .partial_cmp(&a.cosine)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.bm25_rank.cmp(&b.bm25_rank))
    });

    // posS[item_id] = index of that item in the span order.
    let pos_s: std::collections::HashMap<&str, usize> = span
        .iter()
        .enumerate()
        .map(|(i, h)| (h.item_id.as_str(), i))
        .collect();

    // footrule = sum over lexical of |lexical_index - span_index|.
    let footrule: usize = lexical
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let j = pos_s[h.item_id.as_str()];
            i.abs_diff(j)
        })
        .sum();

    // maximum = (n * n) / 2 (integer division, the footrule upper bound);
    // n >= 2 here, so it is never zero.
    let maximum = (n * n) / 2;
    1.0 - footrule as f64 / maximum as f64
}

/// Span-cosine spread (m3): population standard deviation of the cosine values
/// of the scored span hits, computed from f64 casts of the f32 cosines.
/// Returns 0.0 when fewer than 2 scored hits exist. The single-total-hit
/// special case (m3 = 1.0) is handled by the caller. Formula: mean, then
/// sqrt(sum((x - mean)^2) / n).
pub(super) fn span_cosine_spread(scored: &[&crate::span_rerank::SpanRerankHit]) -> f64 {
    let n = scored.len();
    if n < 2 {
        return 0.0;
    }
    let values: Vec<f64> = scored.iter().map(|h| h.cosine as f64).collect();
    let mean = values.iter().sum::<f64>() / n as f64;
    let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
    variance.sqrt()
}
