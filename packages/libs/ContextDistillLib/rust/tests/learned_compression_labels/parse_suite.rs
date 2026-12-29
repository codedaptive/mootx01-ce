//! Parses the vector file into the suite and its cases.

use super::support::{count_field, field, text_field, Case, Suite, SPAN_LAYOUT};

use context_distill_lib::learned_evidence_compression::{
    CompressionStatus, CompressionStrategy, EvidenceSpan,
};
use serde_json::Value;

fn bool_field(object: &Value, key: &str) -> bool {
    field(object, key)
        .as_bool()
        .unwrap_or_else(|| panic!("vector file: `{key}` is not a boolean"))
}

/// Reads one span in the order given by SPAN_LAYOUT.
fn span_from(value: &Value) -> EvidenceSpan {
    let parts = value
        .as_array()
        .unwrap_or_else(|| panic!("vector file: span {value} is not an array"));
    assert_eq!(parts.len(), 4, "vector file: span {value} does not match {SPAN_LAYOUT}");
    let at = |index: usize| -> usize {
        let number = parts[index]
            .as_u64()
            .unwrap_or_else(|| panic!("vector file: span {value} has a non-integer at {index}"));
        usize::try_from(number)
            .unwrap_or_else(|_| panic!("vector file: span {value} does not fit in usize"))
    };
    EvidenceSpan::new(at(0), at(1), at(2), at(3))
}

fn strategy_named(name: &str) -> CompressionStrategy {
    match name {
        "deterministic" => CompressionStrategy::Deterministic,
        "learnedPreferred" => CompressionStrategy::LearnedPreferred,
        "learnedRequired" => CompressionStrategy::LearnedRequired,
        other => panic!("vector file: unknown strategy `{other}`"),
    }
}

fn status_named(name: &str) -> CompressionStatus {
    match name {
        "compressed" => CompressionStatus::Compressed,
        "unchanged" => CompressionStatus::Unchanged,
        "compressionSkipped" => CompressionStatus::CompressionSkipped,
        "budgetUnmet" => CompressionStatus::BudgetUnmet,
        "unavailable" => CompressionStatus::Unavailable,
        other => panic!("vector file: unknown status `{other}`"),
    }
}

fn parse_case(case: &Value) -> Case {
    let expected = field(case, "expected");
    let scores = field(case, "scores")
        .as_array()
        .unwrap_or_else(|| panic!("vector file: scores is not an array"))
        .iter()
        .map(|score| {
            let keep_score = field(score, "keepScore")
                .as_f64()
                .unwrap_or_else(|| panic!("vector file: keepScore is not a number"));
            (span_from(field(score, "span")), keep_score)
        })
        .collect();
    Case {
        name: text_field(case, "name"),
        rule: text_field(case, "rule"),
        source: text_field(case, "source"),
        scores,
        target_tokens: count_field(case, "targetTokens"),
        expected_text: text_field(expected, "text"),
        expected_spans: field(expected, "originalSpans")
            .as_array()
            .unwrap_or_else(|| panic!("vector file: originalSpans is not an array"))
            .iter()
            .map(span_from)
            .collect(),
        expected_status: status_named(&text_field(expected, "status")),
        expected_reason_present: bool_field(expected, "reasonPresent"),
        expected_tokens: count_field(expected, "actualTokens"),
    }
}

pub(super) fn parse_suite(file: &Value) -> Suite {
    assert!(!text_field(file, "description").is_empty(), "vector file: description is empty");
    assert_eq!(
        text_field(file, "spanLayout"),
        SPAN_LAYOUT,
        "vector file: spanLayout does not match the layout this test reads",
    );
    let request = field(file, "request");
    let scorer = field(file, "scorer");
    let retention_rate = field(request, "retentionRate")
        .as_f64()
        .unwrap_or_else(|| panic!("vector file: retentionRate is not a number"));
    Suite {
        source_id: text_field(request, "sourceID"),
        source_revision: text_field(request, "sourceRevision"),
        attribution: text_field(request, "attribution"),
        strategy: strategy_named(&text_field(request, "strategy")),
        tokenizer_budget_id: text_field(request, "tokenizerBudgetID"),
        work_limit: count_field(request, "workLimit"),
        retention_rate,
        package_id: text_field(scorer, "packageID"),
        tokenizer_id: text_field(scorer, "tokenizerID"),
        recipe_id: text_field(scorer, "recipeID"),
        cases: field(file, "cases")
            .as_array()
            .unwrap_or_else(|| panic!("vector file: cases is not an array"))
            .iter()
            .map(parse_case)
            .collect(),
    }
}
