// codechi:test rit
//! Over 150 lines: tests only; the small-files rule starts a new test file past 300 lines.
use super::*;
use super::support::{cat, fixture_rows, null, num};

// DCH-1 (Rust): empty rows yields empty output.
#[test]
fn empty_rows_yields_empty_output() {
    let out = run_dataset_cohesion(&[], 10, SCAN_CAP);
    assert!(out.top_anomalies.is_empty());
    assert_eq!(out.rows_scored, 0);
}

// DCH-2 (Rust): constant numeric column contributes zero to every row score.
#[test]
fn constant_numeric_column_contributes_zero_signal() {
    let rows = vec![vec![num(5.0)], vec![num(5.0)], vec![num(5.0)]];
    let out = run_dataset_cohesion(&rows, 3, SCAN_CAP);
    assert_eq!(out.rows_scored, 3);
    for a in &out.top_anomalies {
        assert_eq!(a.score, 0.0, "constant column: every row score = 0");
    }
}

// DCH-3 (Rust): outlier numeric row has highest score.
// Values: [1,2,3,4,5,6,7,8,9,100], median=5.5, MAD=2.5, scaledMAD=3.7065.
// signal(100)=94.5/3.7065≈25.5; row 9 is the clear outlier.
#[test]
fn numeric_outlier_row_has_highest_score() {
    let values: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 100.0];
    let rows: Vec<Vec<DatasetColumnValue>> = values.iter().map(|&v| vec![num(v)]).collect();
    let out = run_dataset_cohesion(&rows, 1, SCAN_CAP);
    assert_eq!(out.rows_scored, 10);
    let top = out.top_anomalies.first().expect("must have one result");
    assert_eq!(top.row_index, 9, "planted outlier at index 9 must be top anomaly");
    assert!(top.score > 10.0, "outlier z-score ≈ 25.5; score must exceed 10");
}

// DCH-4 (Rust): rare categorical value has higher anomaly than common.
#[test]
fn rare_categorical_value_higher_anomaly_than_common() {
    let mut rows: Vec<Vec<DatasetColumnValue>> = (0..9).map(|_| vec![cat("common")]).collect();
    rows.push(vec![cat("rare")]);
    let out = run_dataset_cohesion(&rows, 1, SCAN_CAP);
    assert_eq!(
        out.top_anomalies.first().map(|a| a.row_index),
        Some(9),
        "the rare categorical at index 9 must be the top anomaly"
    );
}

// DCH-5 (Rust): null values contribute 0.0 to row score.
#[test]
fn null_values_contribute_zero_to_row_score() {
    let mut rows: Vec<Vec<DatasetColumnValue>> = (0..8).map(|_| vec![num(10.0), cat("A")]).collect();
    rows.push(vec![num(50.0), cat("B")]);  // mild outlier at index 8
    rows.push(vec![null(), null()]);         // all-null row at index 9
    let out = run_dataset_cohesion(&rows, 10, SCAN_CAP);
    let null_row = out.top_anomalies.iter().find(|a| a.row_index == 9);
    assert!(null_row.is_some(), "all-null row at index 9 must appear in top_n=10");
    assert_eq!(null_row.unwrap().score, 0.0, "all-null row must have zero score");
}

// DCH-6 (Rust): scan cap limits scored rows.
#[test]
fn scan_cap_limits_scored_rows() {
    let rows: Vec<Vec<DatasetColumnValue>> = (0..100)
        .map(|i| vec![num(i as f64)])
        .collect();
    let out = run_dataset_cohesion(&rows, 3, 5);
    assert_eq!(out.rows_scored, 5);
    for a in &out.top_anomalies {
        assert!(a.row_index < 5, "all row indices must be < max_rows=5");
    }
}

// DCH-7 (Rust): tie-breaking by row_index ascending.
#[test]
fn tie_breaking_by_row_index_ascending() {
    let rows = vec![
        vec![cat("X")],
        vec![cat("X")],
        vec![cat("X")],
    ];
    let out = run_dataset_cohesion(&rows, 3, SCAN_CAP);
    assert_eq!(out.top_anomalies.len(), 3);
    let indices: Vec<usize> = out.top_anomalies.iter().map(|a| a.row_index).collect();
    assert_eq!(indices, vec![0, 1, 2], "tie-break must sort by row_index ascending");
}

// DCH-8 (Rust): SCAN_CAP constant is 10,000.
#[test]
fn scan_cap_constant_is_10000() {
    assert_eq!(SCAN_CAP, 10_000);
}

// DCH-9 (Rust): fixture conformance — planted outlier at row 9 is top anomaly.
//
// Fixture from dataset_vectors.json:
//   Rows 0-2: numeric=2.0, cat="A", label="αλφα"
//   Rows 3-5: numeric=6.0, cat="A", label="αλφα"
//   Rows 6-8: numeric=10.0, cat="B", label="βήτα"
//   Row 9:   numeric=100.0, cat="C", label="γάμα"  ← planted outlier
//
// Score column: median=6.0, MAD=4.0, scaledMAD=1.4826*4.0.
// Category/label freqs: A/αλφα=6/10=0.6, B/βήτα=3/10=0.3, C/γάμα=1/10=0.1.
// Row score ordering: row9 >> rows6-8 > rows0-2 > rows3-5.
//
// Non-ASCII labels ("αλφα", "βήτα", "γάμα") exercise byte-order discipline:
// their rarity signals must be computed correctly via f64::log2 on their
// frequency as UTF-8 strings.
#[test]
fn fixture_conformance_planted_outlier_is_top() {
    let rows = fixture_rows();
    let out = run_dataset_cohesion(&rows, 10, SCAN_CAP);
    assert_eq!(out.rows_scored, 10);

    // Row 9 must be the top anomaly.
    let top = out.top_anomalies.first().expect("must have anomalies");
    assert_eq!(top.row_index, 9, "row 9 (score=100, C, γάμα) must be top anomaly");

    // Build score lookup.
    let mut scores = [0.0_f64; 10];
    for a in &out.top_anomalies {
        scores[a.row_index] = a.score;
    }

    // Score ordering (from derivation comment above):
    //   row9 > rows6-8 > rows0-2 > rows3-5
    assert!(scores[9] > scores[6], "row 9 must exceed rows 6-8");
    assert_eq!(scores[6], scores[7], "rows 6 and 7 must be equal");
    assert_eq!(scores[7], scores[8], "rows 7 and 8 must be equal");
    assert!(scores[6] > scores[0], "rows 6-8 must exceed rows 0-2");
    assert_eq!(scores[0], scores[1], "rows 0 and 1 must be equal");
    assert_eq!(scores[1], scores[2], "rows 1 and 2 must be equal");
    assert!(scores[0] > scores[3], "rows 0-2 must exceed rows 3-5");
    assert_eq!(scores[3], scores[4], "rows 3 and 4 must be equal");
    assert_eq!(scores[4], scores[5], "rows 4 and 5 must be equal");

    // Row 9 score must exceed 2*log2(10) from its two rare categorical values alone.
    // (2 * log2(10) ≈ 6.64; the numeric signal adds further.)
    assert!(
        scores[9] > 2.0 * 10.0_f64.log2(),
        "row 9 score {} must exceed 2*log2(10) ≈ {:.4}",
        scores[9],
        2.0 * 10.0_f64.log2()
    );
}

// DCH-10 (Rust): numeric and categorical signals sum independently.
#[test]
fn numeric_and_categorical_signals_sum_independently() {
    let rows: Vec<Vec<DatasetColumnValue>> = vec![
        vec![num(3.0),   cat("A")],
        vec![num(3.0),   cat("A")],
        vec![num(3.0),   cat("A")],
        vec![num(7.0),   cat("A")],
        vec![num(7.0),   cat("A")],
        vec![num(7.0),   cat("A")],
        vec![num(10.0),  cat("A")],
        vec![num(10.0),  cat("A")],
        vec![num(3.0),   cat("B")],  // row 8: numeric as rows 0-2, rare cat
        vec![num(100.0), cat("B")],  // row 9: extreme numeric and rare cat
    ];
    let out = run_dataset_cohesion(&rows, 10, SCAN_CAP);
    let mut scores = [0.0_f64; 10];
    for a in &out.top_anomalies {
        scores[a.row_index] = a.score;
    }
    assert!(scores[9] > scores[8], "row 9 (extreme+rare) > row 8 (mild+rare)");
    assert!(scores[8] > scores[0], "row 8 (rare cat) > row 0 (common cat) for same numeric");
    assert_eq!(
        out.top_anomalies.first().map(|a| a.row_index),
        Some(9),
        "row 9 must be top anomaly"
    );
}
