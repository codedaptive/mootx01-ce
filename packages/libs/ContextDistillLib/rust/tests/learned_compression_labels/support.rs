//! The vector file and its readers, the parsed suite and cases, the fixed-score scorer
//! and the span renderer the label and tie tests share.

use context_distill_lib::learned_evidence_compression::{
    CompressionStatus, CompressionStrategy, EvidenceSpan, TokenKeepScore, TokenScoreRequest,
    TokenScoreResult, TokenScorer,
};
use serde_json::Value;
use std::path::PathBuf;

pub(super) const VECTOR_PATH: &str = "../Tests/ContextDistillLibTests/Vectors/learned-compression-labels.json";

/// The layout of every span in the vector file. The parser in parse_suite.rs reads spans in this order.
pub(super) const SPAN_LAYOUT: &str = "[startScalar, endScalar, startUTF8Byte, endUTF8Byte]";

/// The caller's Unix epoch milliseconds. The scorer deadline is derived from it,
/// and the scorer in this file never reads it.
pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;

/// The `rule` value of cases that test speaker-label propagation.
pub(super) const SPEAKER_LABEL_RULE: &str = "speakerLabel";

/// The `rule` value of cases that test score ties.
pub(super) const SCORE_TIE_RULE: &str = "scoreTie";

/// The request and scorer fields shared by every case, plus the cases themselves.
pub(super) struct Suite {
    pub(super) source_id: String,
    pub(super) source_revision: String,
    pub(super) attribution: String,
    pub(super) strategy: CompressionStrategy,
    pub(super) tokenizer_budget_id: String,
    pub(super) work_limit: usize,
    pub(super) retention_rate: f64,
    pub(super) package_id: String,
    pub(super) tokenizer_id: String,
    pub(super) recipe_id: String,
    pub(super) cases: Vec<Case>,
}

/// One vector case: its rule, the source, the spans and keep scores the scorer returns,
/// and the expected output.
pub(super) struct Case {
    pub(super) name: String,
    pub(super) rule: String,
    pub(super) source: String,
    pub(super) scores: Vec<(EvidenceSpan, f64)>,
    pub(super) target_tokens: usize,
    pub(super) expected_text: String,
    pub(super) expected_spans: Vec<EvidenceSpan>,
    pub(super) expected_status: CompressionStatus,
    pub(super) expected_reason_present: bool,
    pub(super) expected_tokens: usize,
}

/// A TokenScorer that answers with one fixed set of spans and keep scores.
pub(super) struct VectorScorer {
    pub(super) package_id: String,
    pub(super) tokenizer_id: String,
    pub(super) recipe_id: String,
    pub(super) scores: Vec<TokenKeepScore>,
}

impl TokenScorer for VectorScorer {
    /// Returns the case's spans as the covered spans, with one keep score per span
    /// in order and truncated set to false.
    fn score(&self, _request: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
        Ok(TokenScoreResult {
            package_id: self.package_id.clone(),
            tokenizer_id: self.tokenizer_id.clone(),
            recipe_id: self.recipe_id.clone(),
            covered_spans: self.scores.iter().map(|score| score.span.clone()).collect(),
            scores: self.scores.clone(),
            truncated: false,
        })
    }
}

/// Reads the vector file from the shared Tests directory next to this crate.
pub(super) fn load_vector_file() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(VECTOR_PATH);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    serde_json::from_str(&content).expect("learned-compression-labels.json is valid JSON")
}

pub(super) fn field<'a>(object: &'a Value, key: &str) -> &'a Value {
    object.get(key).unwrap_or_else(|| panic!("vector file: missing `{key}`"))
}

pub(super) fn text_field(object: &Value, key: &str) -> String {
    field(object, key)
        .as_str()
        .unwrap_or_else(|| panic!("vector file: `{key}` is not a string"))
        .to_string()
}

pub(super) fn count_field(object: &Value, key: &str) -> usize {
    let value = field(object, key)
        .as_u64()
        .unwrap_or_else(|| panic!("vector file: `{key}` is not a non-negative integer"));
    usize::try_from(value).unwrap_or_else(|_| panic!("vector file: `{key}` does not fit in usize"))
}

/// Renders spans as [[startScalar,endScalar,startUTF8Byte,endUTF8Byte], ...] for messages.
pub(super) fn layout(spans: &[EvidenceSpan]) -> String {
    let parts: Vec<String> = spans
        .iter()
        .map(|span| {
            format!("[{},{},{},{}]", span.start_scalar, span.end_scalar,
                span.start_utf8_byte, span.end_utf8_byte)
        })
        .collect();
    format!("[{}]", parts.join(","))
}
