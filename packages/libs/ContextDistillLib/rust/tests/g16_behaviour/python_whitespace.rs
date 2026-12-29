// codechi:test zit
//! Python whitespace word units in the compressor's estimate, the source protection
//! spans and learned coverage.

use super::support::{behaviour_span, compress_identity, BehaviourTokenScorer, BEHAVIOUR_WHITESPACE};

use context_distill_lib::learned_evidence_compression::{
    source_protection_spans, AttributedEvidenceBlock, CompressionRequest, CompressionStatus,
    CompressionStrategy, EvidenceSpan,
};

#[test]
fn compression_estimates_python_whitespace_word_units() {
    for separator in BEHAVIOUR_WHITESPACE {
        let source = format!("alpha{separator}beta{separator}gamma");
        let block = AttributedEvidenceBlock::new("words", "1", &source, "speaker", vec![]);
        let request = CompressionRequest::new(
            vec![block.clone()], CompressionStrategy::Deterministic, 3, "cl100k_base", 10,
        );
        let result = compress_identity(&request, None);
        assert_eq!(result.actual_tokens, 3, "separator {separator:?}");
        assert_eq!(result.status, CompressionStatus::Compressed, "separator {separator:?}");
        assert_eq!(result.tokenizer_budget_id, "whitespace-estimate", "separator {separator:?}");
        assert_eq!(result.blocks, vec![block], "separator {separator:?}");
    }
}

#[test]
fn source_protection_spans_use_python_whitespace() {
    for separator in BEHAVIOUR_WHITESPACE {
        let source = format!("zoë:{separator}not{separator}ready.{separator}later");
        // Python splits at scalar offsets 4, 8 and 15: protect the speaker label
        // and the negation clause, excluding the unrelated last word.
        assert_eq!(
            source_protection_spans(&source),
            vec![behaviour_span(&source, 0..4), behaviour_span(&source, 5..15)],
            "separator {separator:?}",
        );
    }
}

#[test]
fn learned_coverage_accepts_python_whitespace_gaps_and_tail() {
    for separator in BEHAVIOUR_WHITESPACE {
        let cases = [
            (
                format!("alpha{separator}beta{separator}gamma{separator}"),
                [0..5, 6..10, 11..16],
                format!("alpha{separator}beta"),
            ),
            (
                format!("alpha beta gamma{separator}"),
                [0..5, 6..10, 11..16],
                "alpha beta".into(),
            ),
            (
                format!("{separator}alpha beta gamma"),
                [1..6, 7..11, 12..17],
                "alpha beta".into(),
            ),
        ];
        for (source, ranges, expected_text) in cases {
            let spans: Vec<EvidenceSpan> = ranges.into_iter()
                .map(|range| behaviour_span(&source, range)).collect();
            let block = AttributedEvidenceBlock::new("coverage", "1", &source, "speaker", vec![]);
            let request = CompressionRequest::new(
                vec![block], CompressionStrategy::LearnedRequired, 2, "cl100k_base", 10,
            ).with_retention_rate(1.0);
            let scorer = BehaviourTokenScorer { spans: spans.clone() };
            let result = compress_identity(&request, Some(&scorer));
            assert_eq!(result.status, CompressionStatus::Compressed, "source {source:?}");
            assert_eq!(result.reason, None, "source {source:?}");
            assert_eq!(result.provider_identity.as_deref(), Some("g16-behaviour"), "source {source:?}");
            // expected_text keeps the source separator between the adjacent kept words.
            assert_eq!(result.blocks.first().map(|block| block.text.as_str()), Some(expected_text.as_str()),
                "source {source:?}");
            assert_eq!(result.retained_original_spans.get("coverage"), Some(&spans[..2].to_vec()),
                "source {source:?}");
            assert_eq!(result.actual_tokens, 2, "source {source:?}");
        }
    }
}
