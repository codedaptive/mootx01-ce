//! The protected-evidence fixture, the scripted scorer and the request builders the
//! learned-evidence compression tests share.

use context_distill_lib::{
    learned_evidence_compression::{AttributedEvidenceBlock, CompressionRequest,
        CompressionStrategy, EvidenceSpan, LLMLinguaScoreResult, LLMLinguaTokenizerFamily,
        LLMLinguaWordScore, TokenKeepScore, TokenScoreRequest, TokenScoreResult, TokenScorer},
    complete_content::ReferenceExpansionLimits,
    converter::ContextDistillConverter, distiller::ContextDistiller, input::DistillationInput,
};
use serde::Deserialize;

const FIXTURE: &str = include_str!("../../../../../kits/GeniusLocusKit/Tests/Fixtures/adr032033/protected-evidence.json");
pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;

#[derive(Deserialize)]
pub(super) struct ProtectedEvidenceFixture {
    pub(super) case_id: String,
    pub(super) source_id: String,
    pub(super) source_revision: String,
    pub(super) text: String,
    pub(super) attribution: String,
    pub(super) protected_text: Vec<String>,
}

#[derive(Clone, Copy)]
pub(super) enum Behavior { Protected, DuplicateIndex, NonFiniteScore, Failure, Adversarial, NativeFailure, NativeProjectionFailure }

pub(super) struct TestScorer(pub(super) Behavior);
impl TokenScorer for TestScorer {
    /// The native (LLMLingua) path fails in the two ways the prefix tests name: the scorer
    /// errors, or it returns a word the projection rejects (a zero cl100k budget count).
    fn score_llmlingua(&self, _request: &TokenScoreRequest) -> Result<Option<LLMLinguaScoreResult>, String> {
        match self.0 {
            Behavior::NativeFailure => Err("fixture native scorer unavailable".into()),
            Behavior::NativeProjectionFailure => Ok(Some(LLMLinguaScoreResult {
                package_id: "test-package".into(), tokenizer_id: "cl100k_base".into(),
                family: LLMLinguaTokenizerFamily::WordPiece,
                words: vec![LLMLinguaWordScore { span: EvidenceSpan::new(0, 1, 0, 1), text: "x".into(),
                    keep_score: 0.5, chunk_index: 0, budget_token_count: 0 }],
            })),
            _ => Ok(None),
        }
    }
    fn score(&self, request: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
        if matches!(self.0, Behavior::Failure) { return Err("fixture provider unavailable".into()); }
        let spans = whitespace_token_spans(&request.text);
        let mut scores: Vec<_> = spans.into_iter().enumerate().map(|(index, span)| TokenKeepScore {
            token_index: index,
            keep_score: {
                let protected=request.protected_spans.iter().any(|value| overlaps(value,&span));
                if matches!(self.0,Behavior::Adversarial) {if protected {0.01} else {0.99}}
                else if protected {0.95} else {0.1}
            },
            span,
        }).collect();
        if matches!(self.0, Behavior::DuplicateIndex) && scores.len() > 1 { scores[1].token_index = 0; }
        if matches!(self.0, Behavior::NonFiniteScore) && !scores.is_empty() { scores[0].keep_score = f64::NAN; }
        Ok(TokenScoreResult { package_id: "test-package".into(),
            tokenizer_id: "whitespace-test-v1".into(), recipe_id: "test-token-score-v1".into(),
            covered_spans: scores.iter().map(|score| score.span.clone()).collect(), scores, truncated: false })
    }
}

pub(super) fn fixture() -> ProtectedEvidenceFixture {
    serde_json::from_str(FIXTURE).expect("protected evidence fixture JSON")
}

pub(super) fn source_span(text: &str, needle: &str) -> EvidenceSpan {
    let byte_start = text.find(needle).expect("protected fixture substring");
    let start_scalar = text[..byte_start].chars().count();
    EvidenceSpan::new(start_scalar, start_scalar + needle.chars().count(),
        byte_start, byte_start + needle.len())
}

pub(super) fn block(value: &ProtectedEvidenceFixture) -> AttributedEvidenceBlock {
    let full = EvidenceSpan::new(0, value.text.chars().count(), 0, value.text.len());
    let mut block = AttributedEvidenceBlock::new(&value.source_id, &value.source_revision,
        &value.text, &value.attribution,
        value.protected_text.iter().map(|needle| source_span(&value.text, needle)).collect());
    block.original_spans = vec![full];
    block
}

pub(super) fn request(block: AttributedEvidenceBlock, strategy: CompressionStrategy, target: usize) -> CompressionRequest {
    CompressionRequest::new(vec![block], strategy, target, "whitespace-test-v1", 100)
}

pub(super) fn deterministic(block: &AttributedEvidenceBlock) -> AttributedEvidenceBlock {
    let output = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64)).distill(&DistillationInput::new(&block.text, ""),
        ContextDistillConverter::IntentSpanV23Attributed);
    let mut result = block.clone();
    result.text = output.ai_text;
    result
}

pub(super) fn marked_fallback(block: &AttributedEvidenceBlock) -> AttributedEvidenceBlock {
    let mut result = block.clone();
    result.text = "deterministic fallback".into();
    result.original_spans.clear();
    result
}

pub(super) fn whitespace_token_spans(text: &str) -> Vec<EvidenceSpan> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut spans = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].1.is_whitespace() { index += 1; continue; }
        let start = index;
        while index < chars.len() && !chars[index].1.is_whitespace() { index += 1; }
        let byte_start = chars[start].0;
        let byte_end = chars.get(index).map(|row| row.0).unwrap_or(text.len());
        spans.push(EvidenceSpan::new(start, index, byte_start, byte_end));
    }
    spans
}

fn overlaps(left: &EvidenceSpan, right: &EvidenceSpan) -> bool {
    left.start_scalar < right.end_scalar && right.start_scalar < left.end_scalar
}

/// R-282: every provider-failure fallback reports `learned provider failed: <detail>`. The
/// detail is the platform's error text, so only the prefix and a non-empty detail are checked.
pub(super) fn assert_fixed_reason_prefix(reason: Option<&str>) {
    let reason = reason.unwrap_or_default();
    let detail = reason.strip_prefix("learned provider failed: ");
    assert!(detail.is_some_and(|text| !text.is_empty()), "reason was {reason:?}");
}
