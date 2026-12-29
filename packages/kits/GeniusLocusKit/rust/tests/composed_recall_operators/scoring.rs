// codechi:test rit
// The scoring operators: per-unit score aggregation and the threshold filter
// with its refusals.

use std::collections::HashMap;

use genius_locus_kit::composed_recall_operators::{
    self as ops, ComposedRecallError, ComposedUnit, ScoreAggregate, ScoreSignal,
};

use super::support::{load, Fixture};

#[test]
fn score_aggregation_max_sum_mean() {
    let f = load();
    for c in &f.operators.score_units {
        let mut input: Vec<ComposedUnit> = c.units.iter().map(|u| f.unit(u)).collect();
        for u in &mut input {
            u.scores.insert("span".to_string(), 0.25);
        }
        let scores: HashMap<String, f64> = c.member_scores.iter().map(|(k, v)| (f.id(k), *v)).collect();
        let out = ops::score_units(&input, c.signal, &scores, c.aggregate);
        let got: Vec<f64> = out.iter().map(|u| u.scores.get(c.signal.name()).copied().unwrap_or(f64::NAN)).collect();
        assert_eq!(got, c.expected, "{}", c.name);
        assert!(out.iter().all(|u| u.scores.get("span") == Some(&0.25)), "{}: the other column is untouched", c.name);
        assert_eq!(f.keys(&out), c.units, "{}: order unchanged", c.name);
    }
}

#[test]
fn score_aggregation_ids_compare_case_insensitively() {
    let f = load();
    let units = vec![f.unit(&["a-s1-1".to_string()])];
    let scores: HashMap<String, f64> = [(f.id("a-s1-1").to_uppercase(), 4.0)].into_iter().collect();
    let out = ops::score_units(&units, ScoreSignal::Bm25, &scores, ScoreAggregate::Max);
    assert_eq!(out[0].scores.get("bm25"), Some(&4.0));
}

fn threshold_units(f: &Fixture) -> Vec<ComposedUnit> {
    f.operators
        .threshold_units
        .iter()
        .map(|spec| {
            let mut u = f.unit(&spec.members);
            u.scores = spec.scores.clone();
            u
        })
        .collect()
}

#[test]
fn threshold_keeps_a_subset_in_order() {
    let f = load();
    let units = threshold_units(&f);
    for c in &f.operators.threshold {
        let out = ops::threshold(&units, &c.ops, c.as_of.map(|o| f.time(o))).expect(&c.name);
        let expected: Vec<ComposedUnit> = c.expected.iter().map(|&i| units[i].clone()).collect();
        assert_eq!(out, expected, "{}", c.name);
    }
}

#[test]
fn threshold_refuses_an_absent_column_or_a_window_without_as_of() {
    let f = load();
    let units = threshold_units(&f);
    for c in &f.operators.threshold_refusals {
        let expected = if c.error == "timeWindowWithoutAsOf" {
            ComposedRecallError::TimeWindowWithoutAsOf
        } else {
            let signal = match c.error.trim_start_matches("absentColumn:") {
                "bm25" => ScoreSignal::Bm25,
                "span" => ScoreSignal::Span,
                "fact" => ScoreSignal::Fact,
                other => panic!("unknown signal {other}"),
            };
            ComposedRecallError::AbsentColumn { signal }
        };
        assert_eq!(ops::threshold(&units, &c.ops, c.as_of.map(|o| f.time(o))), Err(expected), "{}", c.name);
    }
}
