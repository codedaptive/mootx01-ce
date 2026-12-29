// codechi:test zit
use super::*;
use super::support::zero_thresholds;
use std::collections::HashMap;

// DSA-1 (Rust): empty rows produce no rules.
#[test]
fn empty_rows_produce_no_rules() {
    let out = run_dataset_associations(&[], zero_thresholds());
    assert!(out.rules.is_empty());
    assert_eq!(out.row_count, 0);
    assert!(!out.label_overflow);
}

// DSA-2 (Rust): perfectly co-occurring columns produce rules.
#[test]
fn perfectly_co_occurring_columns_produce_rules() {
    let rows = vec![
        [("color".to_string(), "red".to_string()),
         ("fruit".to_string(), "apple".to_string())].into_iter().collect(),
        [("color".to_string(), "red".to_string()),
         ("fruit".to_string(), "apple".to_string())].into_iter().collect(),
        [("color".to_string(), "blue".to_string()),
         ("fruit".to_string(), "blueberry".to_string())].into_iter().collect(),
        [("color".to_string(), "blue".to_string()),
         ("fruit".to_string(), "blueberry".to_string())].into_iter().collect(),
    ];
    let out = run_dataset_associations(&rows, zero_thresholds());
    assert!(!out.rules.is_empty(), "co-occurring columns must produce rules");
    assert_eq!(out.row_count, 4);
    let high_conf: Vec<_> = out.rules.iter().filter(|r| r.confidence >= 0.99).collect();
    assert!(!high_conf.is_empty(), "at least one rule with confidence=1.0");
}

// DSA-3 (Rust): label format is "columnName:value".
#[test]
fn labels_use_column_name_value_format() {
    let rows: Vec<HashMap<String, String>> = vec![
        [("color".to_string(), "red".to_string()),
         ("fruit".to_string(), "apple".to_string())].into_iter().collect(),
        [("color".to_string(), "blue".to_string()),
         ("fruit".to_string(), "blueberry".to_string())].into_iter().collect(),
    ];
    let out = run_dataset_associations(&rows, zero_thresholds());
    for rule in &out.rules {
        assert!(
            rule.antecedent.contains(':'),
            "antecedent '{}' must be 'columnName:value'",
            rule.antecedent
        );
        assert!(
            rule.consequent.contains(':'),
            "consequent '{}' must be 'columnName:value'",
            rule.consequent
        );
    }
}

// DSA-4 (Rust): label overflow flagged when distinct labels exceed 64.
#[test]
fn label_overflow_flagged_at_cap() {
    let rows: Vec<HashMap<String, String>> = (0..70)
        .map(|i| {
            [("id".to_string(), format!("item{i}")),
             ("type".to_string(), "common".to_string())]
                .into_iter()
                .collect()
        })
        .collect();
    let out = run_dataset_associations(&rows, zero_thresholds());
    assert!(out.label_overflow, "70 unique id labels + 1 type label = 71 > 64");
    assert_eq!(out.row_count, 70);
}

// DSA-6 (Rust): determinism — same rows twice yields same output.
#[test]
fn deterministic_output_for_same_input() {
    let rows: Vec<HashMap<String, String>> = vec![
        [("x".to_string(), "1".to_string()),
         ("y".to_string(), "a".to_string())].into_iter().collect(),
        [("x".to_string(), "2".to_string()),
         ("y".to_string(), "b".to_string())].into_iter().collect(),
        [("x".to_string(), "1".to_string()),
         ("y".to_string(), "a".to_string())].into_iter().collect(),
    ];
    let out1 = run_dataset_associations(&rows, zero_thresholds());
    let out2 = run_dataset_associations(&rows, zero_thresholds());
    assert_eq!(out1.row_count, out2.row_count);
    assert_eq!(out1.label_overflow, out2.label_overflow);
    assert_eq!(out1.rules.len(), out2.rules.len());
    for (r1, r2) in out1.rules.iter().zip(out2.rules.iter()) {
        assert_eq!(r1.antecedent, r2.antecedent);
        assert_eq!(r1.consequent, r2.consequent);
    }
}

// DSA-7 (Rust): fixture conformance — 4-row dataset from dataset_vectors.json.
// color:red↔fruit:apple and color:blue↔fruit:blueberry are perfect co-occurrences.
#[test]
fn fixture_conformance_four_row_dataset() {
    // Rows from the datasetAssociations fixture in dataset_vectors.json.
    let rows: Vec<HashMap<String, String>> = vec![
        [("color".to_string(), "red".to_string()),
         ("fruit".to_string(), "apple".to_string())].into_iter().collect(),
        [("color".to_string(), "red".to_string()),
         ("fruit".to_string(), "apple".to_string())].into_iter().collect(),
        [("color".to_string(), "blue".to_string()),
         ("fruit".to_string(), "blueberry".to_string())].into_iter().collect(),
        [("color".to_string(), "blue".to_string()),
         ("fruit".to_string(), "blueberry".to_string())].into_iter().collect(),
    ];
    let expected_labels = ["color:blue", "color:red", "fruit:apple", "fruit:blueberry"];
    let out = run_dataset_associations(&rows, zero_thresholds());
    assert_eq!(out.row_count, 4);
    assert!(!out.label_overflow);
    // All rule labels must be in the expected vocabulary.
    for rule in &out.rules {
        assert!(
            expected_labels.contains(&rule.antecedent.as_str()),
            "unexpected antecedent label '{}'",
            rule.antecedent
        );
        assert!(
            expected_labels.contains(&rule.consequent.as_str()),
            "unexpected consequent label '{}'",
            rule.consequent
        );
    }
}
