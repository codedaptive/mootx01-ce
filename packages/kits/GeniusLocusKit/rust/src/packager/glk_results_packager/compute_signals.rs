// packager/glk_results_packager/compute_signals.rs — computes the four gate
// signals (m1..m4) for a recall result.
use super::super::{GLKConfidenceSignals, PackagerThresholds};
use super::lane_signals::{span_cosine_spread, span_rerank_agreement};
use super::GLKResultsPackager;
use crate::recall::GLKRecallResult;

impl GLKResultsPackager {
    pub(super) fn compute_signals(
        &self,
        result: &GLKRecallResult,
        composed_answer: &str,
        thresholds: &PackagerThresholds,
    ) -> GLKConfidenceSignals {
        let hits = &result.hits;
        let eps: f64 = 1e-9;

        // m1: top-margin = (score[0] - score[1]) / max(score[0], epsilon).
        let m1 = if hits.len() >= 2 {
            let s0 = hits[0].score.final_score as f64;
            let s1 = hits[1].score.final_score as f64;
            ((s0 - s1) / s0.max(eps)).max(0.0)
        } else if hits.len() == 1 {
            // Only one hit — treat as perfect margin.
            1.0
        } else {
            0.0
        };

        // Collect the SpanRerankHit of every hit in hits.prefix(10) that carries
        // one, in returned order. Used for both m2 and m3.
        let scored: Vec<&crate::span_rerank::SpanRerankHit> = hits
            .iter()
            .take(10)
            .filter_map(|h| h.span_hit.as_ref())
            .collect();

        // m2: lane agreement — normalised Spearman footrule between the lexical
        // order (bm25_rank ascending) and the span order (cosine descending, ties
        // by bm25_rank ascending) of the span-scored top-10 hits.
        // 0.0 when no span hits are available.
        let m2 = span_rerank_agreement(&scored);

        // m3: population stddev of span cosines over the span-scored top-10 hits.
        // Special cases (the single-hit WEAK guard is on total hits, not scored hits):
        //   hits empty    -> 0.0
        //   hits.len == 1 -> 1.0  (WEAK must not fire on the only hit)
        //   else scored < 2 -> 0.0 (no useful encoder signal for a multi-hit result)
        //   else stddev of cosines.
        let m3 = if hits.is_empty() {
            // No candidates: spread undefined -> 0.0.
            0.0
        } else if hits.len() == 1 {
            // Single candidate: maximum margin — WEAK must not fire on m3 for
            // the only result regardless of whether it has a span hit.
            1.0
        } else {
            // Multi-hit: use span cosine spread. span_cosine_spread returns 0.0
            // when fewer than 2 span hits exist, which fires WEAK on a result
            // the encoder did not contribute to.
            span_cosine_spread(&scored)
        };

        // m4: word-boundary containment.
        // >=60% of the distinctive words in `composed_answer` must appear in the
        // top citation's drawer content. With no answer text or no top content
        // the signal is undefined and reads false: an empty answer must never
        // count as contained.
        let top_content = hits
            .first()
            .and_then(|h| h.drawer.as_ref())
            .map(|d| d.content.as_str())
            .unwrap_or("");
        let m4 = if composed_answer.is_empty() || top_content.is_empty() {
            false
        } else {
            self.word_boundary_containment(composed_answer, top_content, 0.60)
        };

        // t3_prime is consumed by the gate comparison upstream; read here so the
        // compiler does not warn about the unused parameter.
        let _ = thresholds;

        // Round m1/m2/m3 to 2 decimal places before gate comparisons.
        // `(v * 100.0).round() / 100.0` — f64::round() rounds half away from zero.
        // Without this step, values like m1=0.245 compare as < t1=0.25 and
        // misclassify to INTERMEDIATE; after rounding they compare as == 0.25
        // and reach CONFIDENT.
        fn round2(v: f64) -> f64 {
            (v * 100.0).round() / 100.0
        }

        GLKConfidenceSignals {
            m1: round2(m1),
            m2: round2(m2),
            m3: round2(m3),
            m4,
        }
    }
}
