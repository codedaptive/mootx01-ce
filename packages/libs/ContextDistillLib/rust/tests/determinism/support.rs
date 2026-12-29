//! Fixtures for the determinism tests: a visible-reference source, and a scorer that
//! records the deadline of each scoring call.

use context_distill_lib::complete_content::{REPEAT_LEGEND, VISIBLE_NOTICE};
use context_distill_lib::learned_evidence_compression::{
    AttributedEvidenceBlock, EvidenceSpan, LLMLinguaScoreResult, TokenKeepScore, TokenScoreRequest,
    TokenScoreResult, TokenScorer,
};
use std::sync::Mutex;

/// A visible-reference source: one DEFINE line of `definition_bytes` bytes followed by
/// `repeat_count` REPEAT references. The expansion is `(definition_bytes + 1)` bytes
/// for each of the `repeat_count + 1` lines, so 200 and 20 expand to 4,221 bytes
/// from an 872-byte source.
pub(super) fn visible_source(definition_bytes: usize, repeat_count: usize) -> String {
    let body = format!(
        "[[TSREF:1 DEFINE]] {}\n{}",
        "x".repeat(definition_bytes),
        "[[TSREF:1 REPEAT]]\n".repeat(repeat_count)
    );
    format!("{VISIBLE_NOTICE}{REPEAT_LEGEND}{body}")
}

/// Whitespace-delimited token spans with Unicode scalar and UTF-8 byte offsets.
/// The test source is ASCII, so the scalar and byte offsets coincide.
fn whitespace_token_spans(text: &str) -> Vec<EvidenceSpan> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut spans = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].1.is_whitespace() {
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len() && !chars[index].1.is_whitespace() {
            index += 1;
        }
        let byte_start = chars[start].0;
        let byte_end = chars.get(index).map(|row| row.0).unwrap_or(text.len());
        spans.push(EvidenceSpan::new(start, index, byte_start, byte_end));
    }
    spans
}

pub(super) fn keep_original(block: &AttributedEvidenceBlock) -> AttributedEvidenceBlock {
    block.clone()
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct DeadlineCall {
    pub(super) method: &'static str,
    pub(super) deadline_millis: i64,
}

/// Records each scoring method and its deadline. Its `score` answer is a valid
/// whitespace projection, so the compressor reaches `score` after
/// `score_llmlingua` returns `None`.
#[derive(Default)]
pub(super) struct RecordingScorer {
    calls: Mutex<Vec<DeadlineCall>>,
}

impl RecordingScorer {
    pub(super) fn take_calls(&self) -> Vec<DeadlineCall> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}

impl TokenScorer for RecordingScorer {
    fn score_llmlingua(
        &self,
        request: &TokenScoreRequest,
    ) -> Result<Option<LLMLinguaScoreResult>, String> {
        self.calls.lock().unwrap().push(DeadlineCall {
            method: "score_llmlingua",
            deadline_millis: request.deadline_millis,
        });
        Ok(None)
    }

    fn score(&self, request: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
        self.calls.lock().unwrap().push(DeadlineCall {
            method: "score",
            deadline_millis: request.deadline_millis,
        });
        let scores: Vec<TokenKeepScore> = whitespace_token_spans(&request.text)
            .into_iter()
            .enumerate()
            .map(|(token_index, span)| TokenKeepScore {
                token_index,
                span,
                keep_score: 0.5,
            })
            .collect();
        Ok(TokenScoreResult {
            package_id: "determinism-package".into(),
            tokenizer_id: "whitespace-test-v1".into(),
            recipe_id: "determinism-recipe-v1".into(),
            covered_spans: scores.iter().map(|score| score.span.clone()).collect(),
            scores,
            truncated: false,
        })
    }
}
