//! Runs one vector case through `compress` and lists how it differs from the vector file.

use super::support::{layout, Case, Suite, VectorScorer, NOW_MILLIS, SCORE_TIE_RULE};

use context_distill_lib::learned_evidence_compression::{
    compress, AttributedEvidenceBlock, CompressionRequest, EvidenceSpan, TokenKeepScore,
};

/// Runs one case through `compress` and returns its mismatches. An empty result
/// means the case matches the vector file. Each message names the case.
pub(super) fn check_case(suite: &Suite, case: &Case) -> Vec<String> {
    let name = case.name.as_str();
    let mut mismatches = Vec::new();
    if case.rule == SCORE_TIE_RULE {
        // A tie exists only if the file keeps the sign of -0.0 and of +0.0. A reader that
        // drops the sign would read both as +0.0, and the case would pass for the wrong reason.
        if !case.scores.iter().any(|(_, score)| *score == 0.0 && score.is_sign_negative()) {
            mismatches.push(format!("case `{name}`: the file must hold a -0.0 keep score"));
        }
        if !case.scores.iter().any(|(_, score)| *score == 0.0 && score.is_sign_positive()) {
            mismatches.push(format!("case `{name}`: the file must hold a +0.0 keep score"));
        }
    }
    let block = AttributedEvidenceBlock::new(
        &suite.source_id,
        &suite.source_revision,
        &case.source,
        &suite.attribution,
        Vec::new(),
    );
    let request = CompressionRequest::new(
        vec![block],
        suite.strategy,
        case.target_tokens,
        &suite.tokenizer_budget_id,
        suite.work_limit,
    )
    .with_retention_rate(suite.retention_rate);
    let scorer = VectorScorer {
        package_id: suite.package_id.clone(),
        tokenizer_id: suite.tokenizer_id.clone(),
        recipe_id: suite.recipe_id.clone(),
        scores: case
            .scores
            .iter()
            .enumerate()
            .map(|(token_index, (span, keep_score))| TokenKeepScore {
                token_index,
                span: span.clone(),
                keep_score: *keep_score,
            })
            .collect(),
    };
    let result = compress(&request, Some(&scorer), NOW_MILLIS, Clone::clone);

    if result.status != case.expected_status {
        mismatches.push(format!(
            "case `{name}`: status expected {:?}, actual {:?}",
            case.expected_status, result.status,
        ));
    }
    let reason_present = result.reason.is_some();
    if reason_present != case.expected_reason_present {
        mismatches.push(format!(
            "case `{name}`: reason present expected {}, actual {reason_present} ({:?})",
            case.expected_reason_present, result.reason,
        ));
    }
    let provider = result.provider_identity.as_deref();
    if provider != Some(suite.package_id.as_str()) {
        mismatches.push(format!(
            "case `{name}`: providerIdentity expected {:?}, actual {provider:?}",
            suite.package_id,
        ));
    }
    if result.actual_tokens != case.expected_tokens {
        mismatches.push(format!(
            "case `{name}`: actualTokens expected {}, actual {}",
            case.expected_tokens, result.actual_tokens,
        ));
    }
    let retained: &[EvidenceSpan] = result
        .retained_original_spans
        .get(&suite.source_id)
        .map(|spans| spans.as_slice())
        .unwrap_or(&[]);
    if retained != case.expected_spans.as_slice() {
        mismatches.push(format!(
            "case `{name}`: retained_original_spans[{}] expected {}, actual {}",
            suite.source_id,
            layout(&case.expected_spans),
            layout(retained),
        ));
    }

    let output = match result.blocks.as_slice() {
        [only] => Some(only),
        blocks => {
            mismatches.push(format!(
                "case `{name}`: output blocks expected 1, actual {}",
                blocks.len(),
            ));
            None
        }
    };
    if let Some(block) = output {
        if block.text.as_bytes() != case.expected_text.as_bytes() {
            mismatches.push(format!(
                "case `{name}`: text expected {:?}, actual {:?}",
                case.expected_text, block.text,
            ));
        }
        if block.original_spans != case.expected_spans {
            mismatches.push(format!(
                "case `{name}`: block original_spans expected {}, actual {}",
                layout(&case.expected_spans),
                layout(&block.original_spans),
            ));
        }
    }
    if !mismatches.is_empty() {
        // One line with every value Rust produced, so a failing case can be read
        // without rerunning it.
        let actual_text = match output {
            Some(block) => format!("{:?}", block.text),
            None => "(no single output block)".to_string(),
        };
        let actual_spans = match output {
            Some(block) => layout(&block.original_spans),
            None => "(none)".to_string(),
        };
        mismatches.push(format!(
            "case `{name}`: actual text {actual_text}, spans {actual_spans}, \
             actualTokens {}, status {:?}, reason {:?}, providerIdentity {provider:?}",
            result.actual_tokens, result.status, result.reason,
        ));
    }
    mismatches
}
