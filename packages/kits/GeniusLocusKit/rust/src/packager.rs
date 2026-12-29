// packager.rs — GLKResultsPackager.
//
// Post-recall, pre-presentation packager that determines the response
// shape adjective (never/always/auto), computes the four gate signals,
// applies the WEAK -> CONFIDENT -> INTERMEDIATE gate, applies the score-cliff
// row cutoff, and returns a `GLKPackagedResult` for the ARIA boundary to
// render.
//
// ## Gate signals
//   m1 — Top-margin: (score[0] - score[1]) / max(score[0], epsilon).  Measures
//         how decisively the top hit leads the second.
//   m2 — Lane agreement: normalised Spearman footrule between the lexical head
//         order (bm25_rank ascending) and the span rerank order (cosine
//         descending, ties by bm25_rank ascending) over the span-scored top-10
//         hits. 1.0 when they agree perfectly, 0.0 when fully reversed.
//         Stays 0.0 when no span hits are available.
//   m3 — Span cosine spread: population standard deviation of the span cosines
//         over the span-scored top-10 hits. A non-zero spread signals that the
//         encoder found discriminative evidence. 0.0 when fewer than 2 span
//         hits exist (triggers WEAK for multi-hit results); 1.0 for the
//         single-total-hit special case (WEAK must not fire on the only hit).
//   m4 — Word-boundary containment: >=60% of the distinctive words in the
//         composed answer appear in the top hit's drawer content. Guards against
//         hallucinated answers that do not trace to the top citation.
//
// ## Gate decision (order is load-bearing — WEAK checked first)
//   WEAK        — m1 < t1'  OR  m3 < t3'
//   CONFIDENT   — m1 >= t1  AND  m2 >= t2  AND  m4 = true
//   INTERMEDIATE — neither of the above
//
// ## Response levels
//   L0AnswerOnly — answer block with no result rows (CONFIDENT only)
//   L1Full       — answer block + rows (CONFIDENT or INTERMEDIATE)
//   RowsOnly     — dense rows, no answer block (WEAK or answer:never)
//
// ## Score-cliff row cutoff
//   Start including rows at index 0. After the kMin-th row has been included,
//   check each successive gap. Stop (exclusive) when a gap >= c * spread fires.
//   If no cliff fires, include up to kMax rows.
//
// Conformance is gated by the golden-pin tests in `tests/packager_parity.rs`.

mod glk_answer_block;
mod glk_confidence_signals;
mod glk_packaged_result;
mod glk_response_level;
mod glk_results_packager;
mod packager_answer_mode;
mod packager_confidence_level;
mod packager_thresholds;

#[cfg(test)]
mod packager_tests;

pub use glk_answer_block::GLKAnswerBlock;
pub use glk_confidence_signals::GLKConfidenceSignals;
pub use glk_packaged_result::GLKPackagedResult;
pub use glk_response_level::GLKResponseLevel;
pub use glk_results_packager::GLKResultsPackager;
pub use packager_answer_mode::PackagerAnswerMode;
pub use packager_confidence_level::PackagerConfidenceLevel;
pub use packager_thresholds::PackagerThresholds;
