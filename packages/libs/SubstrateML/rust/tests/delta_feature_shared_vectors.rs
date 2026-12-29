// codechi:test zit
// delta_feature_shared_vectors.rs
//
// Shared-vector conformance for DeltaFeatureExtractor (SUBSTRATEML_SPEC § 5.24.2).
//
// Every row of Tests/SharedVectors/delta_feature_shared_vectors.tsv runs through the
// public entry points DeltaFeatureExtractor::analyze_numerical and
// DeltaFeatureExtractor::analyze_categorical. The Swift port runs the same table, and
// both ports must agree exactly.
//
// The table is the parity contract. Its inputs and expected values MUST NOT be edited
// to make a test pass. If a row fails, fix the algorithm.
//
// Comparison rules (the table header defines them):
//   - deltaType: compared with DeltaType::as_str().
//   - terminalValue: compared byte for byte as a string.
//   - convergenceScore and confidence: f32, compared within F32_TOLERANCE.
//   - slope: '-' means None; otherwise exact f32 equality.
//   - term rows: a one-observation numerical sequence [value] at decay 0.8. Only
//     terminalValue is compared.
//
// Timestamps are 0.0, 1.0, 2.0, ... Classification reads only the values, so the
// timestamps exist only to satisfy the (value, timestamp) input shape.
//
// Each test collects every mismatching field across all rows of its kind and fails
// once at the end, so one run lists the full set of divergent rows.

use substrate_ml::delta_feature_extractor::DeltaFeatureExtractor;

const FIXTURE: &str = include_str!("../../Tests/SharedVectors/delta_feature_shared_vectors.tsv");

// The table writes f32 fields in short decimal form (for example 0.6666667), so they
// are compared within this absolute tolerance rather than exactly.
const F32_TOLERANCE: f32 = 1e-6;

// Term rows are one-observation NUM sequences, so they take the NUM default decay
// rate from SUBSTRATEML_SPEC § 5.24.2.
const TERM_DECAY_LAMBDA: f32 = 0.8;

#[derive(Default)]
struct Table {
    num: Vec<NumRow>,
    cat: Vec<CatRow>,
    term: Vec<TermRow>,
}

struct NumRow {
    id: &'static str,
    values: Vec<f64>,
    decay_lambda: f32,
    delta_type: &'static str,
    terminal_value: &'static str,
    convergence_score: f32,
    confidence: f32,
    slope: Option<f32>,
}

struct CatRow {
    id: &'static str,
    values: Vec<String>,
    decay_lambda: f32,
    delta_type: &'static str,
    terminal_value: &'static str,
    convergence_score: f32,
    confidence: f32,
}

struct TermRow {
    id: &'static str,
    value: f64,
    terminal_value: &'static str,
}

/// Parses the whole table. Blank lines and '#' comment lines are skipped. An unknown
/// row kind, or a field count that does not match its kind, panics: a malformed table
/// fails the run instead of silently dropping rows.
fn load_table() -> Table {
    let mut table = Table::default();
    for line in FIXTURE
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let f: Vec<&'static str> = line.split('|').collect();
        match f[0] {
            "num" => {
                expect_fields(line, &f, 9);
                table.num.push(NumRow {
                    id: f[1],
                    values: parse_f64_list(f[2]),
                    decay_lambda: parse_f32(f[3]),
                    delta_type: f[4],
                    terminal_value: f[5],
                    convergence_score: parse_f32(f[6]),
                    confidence: parse_f32(f[7]),
                    slope: parse_slope(f[8]),
                });
            }
            "cat" => {
                expect_fields(line, &f, 8);
                table.cat.push(CatRow {
                    id: f[1],
                    values: parse_str_list(f[2]),
                    decay_lambda: parse_f32(f[3]),
                    delta_type: f[4],
                    terminal_value: f[5],
                    convergence_score: parse_f32(f[6]),
                    confidence: parse_f32(f[7]),
                });
            }
            "term" => {
                expect_fields(line, &f, 4);
                table.term.push(TermRow {
                    id: f[1],
                    value: parse_f64(f[2]),
                    terminal_value: f[3],
                });
            }
            unknown => panic!("unknown delta-feature vector row kind: {unknown}"),
        }
    }
    table
}

fn expect_fields(line: &str, fields: &[&str], want: usize) {
    assert_eq!(
        fields.len(),
        want,
        "row has {} fields, expected {want}: {line}",
        fields.len()
    );
}

/// An empty field is the empty sequence.
fn parse_f64_list(field: &str) -> Vec<f64> {
    if field.is_empty() {
        return Vec::new();
    }
    field.split(',').map(parse_f64).collect()
}

/// An empty field is the empty sequence.
fn parse_str_list(field: &str) -> Vec<String> {
    if field.is_empty() {
        return Vec::new();
    }
    field.split(',').map(str::to_string).collect()
}

// str::parse::<f64> accepts nan, inf, -inf, and -0.0 as the table spells them.
fn parse_f64(field: &str) -> f64 {
    field
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("bad f64 field {field:?}: {e}"))
}

fn parse_f32(field: &str) -> f32 {
    field
        .parse::<f32>()
        .unwrap_or_else(|e| panic!("bad f32 field {field:?}: {e}"))
}

/// '-' is the table's spelling of None.
fn parse_slope(field: &str) -> Option<f32> {
    if field == "-" {
        None
    } else {
        Some(parse_f32(field))
    }
}

/// (value, timestamp) pairs with timestamps 0.0, 1.0, 2.0, ...
fn numerical_sequence(values: &[f64]) -> Vec<(f64, f64)> {
    values
        .iter()
        .enumerate()
        .map(|(i, &v)| (v, i as f64))
        .collect()
}

/// (value, timestamp) pairs with timestamps 0.0, 1.0, 2.0, ...
fn categorical_sequence(values: &[String]) -> Vec<(String, f64)> {
    values
        .iter()
        .enumerate()
        .map(|(i, v)| (v.clone(), i as f64))
        .collect()
}

/// Records a mismatch unless the two strings are byte-for-byte equal.
fn check_str(out: &mut Vec<String>, id: &str, field: &str, expected: &str, actual: &str) {
    if expected != actual {
        out.push(format!(
            "{id} | {field} | expected {expected:?} | actual {actual:?}"
        ));
    }
}

/// Records a mismatch unless the two f32 values agree within F32_TOLERANCE. A NaN on
/// either side makes the comparison false, so it is recorded as a mismatch.
fn check_f32(out: &mut Vec<String>, id: &str, field: &str, expected: f32, actual: f32) {
    let within = (actual - expected).abs() <= F32_TOLERANCE;
    if !within {
        out.push(format!(
            "{id} | {field} | expected {expected:?} | actual {actual:?}"
        ));
    }
}

/// Records a mismatch unless the two slopes are exactly equal (None equals None).
fn check_slope(out: &mut Vec<String>, id: &str, expected: Option<f32>, actual: Option<f32>) {
    if expected != actual {
        out.push(format!(
            "{id} | slope | expected {} | actual {}",
            fmt_slope(expected),
            fmt_slope(actual)
        ));
    }
}

fn fmt_slope(slope: Option<f32>) -> String {
    match slope {
        Some(v) => format!("{v:?}"),
        None => "-".to_string(),
    }
}

/// Fails once, listing every recorded mismatch. Also fails when the kind has no rows,
/// so an empty table cannot pass vacuously.
fn finish(kind: &str, total: usize, mismatches: &[String]) {
    assert!(total > 0, "shared table has no {kind} rows");
    assert!(
        mismatches.is_empty(),
        "{} mismatched field(s) across {total} {kind} rows:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

#[test]
fn num_rows_match_shared_table() {
    let table = load_table();
    let mut mismatches = Vec::new();
    for row in &table.num {
        let actual = DeltaFeatureExtractor::analyze_numerical(
            &numerical_sequence(&row.values),
            row.decay_lambda,
        );
        check_str(
            &mut mismatches,
            row.id,
            "deltaType",
            row.delta_type,
            actual.delta_type.as_str(),
        );
        check_str(
            &mut mismatches,
            row.id,
            "terminalValue",
            row.terminal_value,
            &actual.terminal_value,
        );
        check_f32(
            &mut mismatches,
            row.id,
            "convergenceScore",
            row.convergence_score,
            actual.convergence_score,
        );
        check_f32(
            &mut mismatches,
            row.id,
            "confidence",
            row.confidence,
            actual.confidence,
        );
        check_slope(&mut mismatches, row.id, row.slope, actual.slope);
    }
    finish("num", table.num.len(), &mismatches);
}

#[test]
fn cat_rows_match_shared_table() {
    let table = load_table();
    let mut mismatches = Vec::new();
    for row in &table.cat {
        let actual = DeltaFeatureExtractor::analyze_categorical(
            &categorical_sequence(&row.values),
            row.decay_lambda,
        );
        check_str(
            &mut mismatches,
            row.id,
            "deltaType",
            row.delta_type,
            actual.delta_type.as_str(),
        );
        check_str(
            &mut mismatches,
            row.id,
            "terminalValue",
            row.terminal_value,
            &actual.terminal_value,
        );
        check_f32(
            &mut mismatches,
            row.id,
            "convergenceScore",
            row.convergence_score,
            actual.convergence_score,
        );
        check_f32(
            &mut mismatches,
            row.id,
            "confidence",
            row.confidence,
            actual.confidence,
        );
    }
    finish("cat", table.cat.len(), &mismatches);
}

/// Term rows pin the numerical terminalValue string. The table's expected strings use
/// Swift's Double.description form (see the table header), so the comparison is exact
/// string equality. The value goes through analyze_numerical, so the formatting under
/// test is the one the extractor ships.
#[test]
fn term_rows_match_shared_table() {
    let table = load_table();
    let mut mismatches = Vec::new();
    for row in &table.term {
        let actual =
            DeltaFeatureExtractor::analyze_numerical(&[(row.value, 0.0)], TERM_DECAY_LAMBDA);
        check_str(
            &mut mismatches,
            row.id,
            "terminalValue",
            row.terminal_value,
            &actual.terminal_value,
        );
    }
    finish("term", table.term.len(), &mismatches);
}
