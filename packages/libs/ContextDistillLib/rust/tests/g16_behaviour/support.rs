//! The separators, span builder, fixed-span scorer and `compress` wrapper the G-16
//! behaviour tests share.

use context_distill_lib::learned_evidence_compression::{
    compress, CompressionRequest, CompressionResult, EvidenceSpan, TokenKeepScore,
    TokenScoreRequest, TokenScoreResult, TokenScorer,
};
use std::ops::Range;

pub(super) const BEHAVIOUR_WHITESPACE: [char; 7] = [
    '\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}', '\u{85}', '\u{2028}', '\u{2029}',
];

pub(super) fn behaviour_span(source: &str, range: Range<usize>) -> EvidenceSpan {
    let scalars: Vec<char> = source.chars().collect();
    EvidenceSpan::new(
        range.start,
        range.end,
        scalars[..range.start].iter().map(|scalar| scalar.len_utf8()).sum(),
        scalars[..range.end].iter().map(|scalar| scalar.len_utf8()).sum(),
    )
}

pub(super) struct BehaviourTokenScorer {
    pub(super) spans: Vec<EvidenceSpan>,
}

impl TokenScorer for BehaviourTokenScorer {
    fn score(&self, _request: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
        Ok(TokenScoreResult {
            package_id: "g16-behaviour".into(),
            tokenizer_id: "fixed-python-word-spans".into(),
            recipe_id: "equal-word-scores".into(),
            covered_spans: self.spans.clone(),
            scores: self.spans.iter().enumerate().map(|(token_index, span)| TokenKeepScore {
                token_index,
                span: span.clone(),
                keep_score: 0.5,
            }).collect(),
            truncated: false,
        })
    }
}

pub(super) fn compress_identity(
    request: &CompressionRequest,
    scorer: Option<&dyn TokenScorer>,
) -> CompressionResult {
    // All calls to `compress` in this module go through this helper, so a change
    // to its signature is one edit. The fixed instant (the Swift tests use the same
    // 1_700_000_000 s) only sets scorer deadlines, which these tests do not read.
    compress(request, scorer, 1_700_000_000_000, Clone::clone)
}
