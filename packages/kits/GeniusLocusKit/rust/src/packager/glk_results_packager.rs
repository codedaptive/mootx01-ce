// packager/glk_results_packager.rs — the packager and its `package` entry point.
// Signal, containment and cliff helpers live in the `glk_results_packager/`
// folder beside this file.

use super::{GLKAnswerBlock, GLKPackagedResult, GLKResponseLevel, PackagerAnswerMode, PackagerConfidenceLevel, PackagerThresholds};
use crate::recall::GLKRecallResult;
mod cliff_cutoff;
mod compute_signals;
mod lane_signals;
mod word_boundary_containment;

/// Post-recall, pre-presentation packager.
///
/// Entry point is `package()`. All methods are pure functions over the supplied
/// inputs — no mutable state, no I/O. `GLKResultsPackager` does NOT call
/// `GroundedSynthesis`; the composed answer is injected by the AriaMcpKit layer.
pub struct GLKResultsPackager;

impl GLKResultsPackager {
    pub fn new() -> Self {
        Self
    }

    /// Package a recall result according to the requested `mode`.
    ///
    /// - `result`:          The scored recall result from the Recall Director.
    /// - `mode`:            The answer adjective from the ARIA caller.
    /// - `composed_answer`: The synthesis output injected by the AriaMcpKit layer.
    ///                      `None` for `Never` mode (and ignored in the fast path).
    /// - `thresholds`:      Gate thresholds; pass `PackagerThresholds::default()` in
    ///                      normal operation.
    pub fn package(
        &self,
        result: &GLKRecallResult,
        mode: PackagerAnswerMode,
        composed_answer: Option<&str>,
        thresholds: PackagerThresholds,
    ) -> GLKPackagedResult {
        let total_count = result.hits.len();

        // --- answer:never fast path ---
        // No gate computation, no cliff cutoff; return all hits as rows.
        if mode == PackagerAnswerMode::Never {
            return GLKPackagedResult {
                level: GLKResponseLevel::RowsOnly,
                answer_block: None,
                rows: result.hits.clone(),
                total_count,
            };
        }

        // --- compute gate signals ---
        let signals = self.compute_signals(result, composed_answer.unwrap_or(""), &thresholds);

        // --- gate decision (WEAK checked first — order is load-bearing) ---
        let confidence = if signals.m1 < thresholds.t1_prime || signals.m3 < thresholds.t3_prime {
            PackagerConfidenceLevel::Weak
        } else if signals.m1 >= thresholds.t1 && signals.m2 >= thresholds.t2 && signals.m4 {
            PackagerConfidenceLevel::Confident
        } else {
            PackagerConfidenceLevel::Intermediate
        };

        // --- apply cliff cutoff ---
        let rows = self.cliff_cutoff(&result.hits, &thresholds);

        // --- select response level and build answer block ---
        //
        // Spec §5: WEAK carries NO answer block — the answer is suppressed
        // universally when confidence is WEAK, regardless of mode.
        // answer:always: WEAK → RowsOnly (no block); CONFIDENT or INTERMEDIATE
        //   → L1Full (answer + rows). answer:always never produces L0AnswerOnly
        //   because the caller explicitly wants rows alongside the answer.
        // answer:auto: gate decides — CONFIDENT → L0AnswerOnly, INTERMEDIATE → L1Full,
        //   WEAK → RowsOnly.
        let level = match mode {
            PackagerAnswerMode::Never => unreachable!("handled above"),
            PackagerAnswerMode::Always => match confidence {
                PackagerConfidenceLevel::Weak => GLKResponseLevel::RowsOnly,
                _ => GLKResponseLevel::L1Full,
            },
            PackagerAnswerMode::Auto => match confidence {
                PackagerConfidenceLevel::Confident => GLKResponseLevel::L0AnswerOnly,
                PackagerConfidenceLevel::Intermediate => GLKResponseLevel::L1Full,
                PackagerConfidenceLevel::Weak => GLKResponseLevel::RowsOnly,
            },
        };

        // Build the answer block only when confidence is not WEAK (spec §5).
        // WEAK responses carry no answer block — suppressed unconditionally.
        let answer_block = if confidence != PackagerConfidenceLevel::Weak {
            // Citation IDs: the first five HYDRATED hits before cliff cutoff.
            // An unhydrated hit (tombstoned row) is skipped, not counted.
            let citation_ids: Vec<String> = result
                .hits
                .iter()
                .take(5)
                .filter_map(|h| h.drawer.as_ref().map(|d| d.id.clone()))
                .collect();

            Some(GLKAnswerBlock {
                answer: composed_answer.unwrap_or("").to_string(),
                confidence_level: confidence,
                citation_ids,
                signals,
            })
        } else {
            None
        };

        let response_rows = match level {
            GLKResponseLevel::L0AnswerOnly => vec![],
            _ => rows,
        };

        GLKPackagedResult {
            level,
            answer_block,
            rows: response_rows,
            total_count,
        }
    }
}

impl Default for GLKResultsPackager {
    fn default() -> Self {
        Self::new()
    }
}
