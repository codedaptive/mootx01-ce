// codechi:test zit
//! G16 oracle tests for the Python text helpers.

// Expectations come from Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json,
// which Oracle/gen_g16_vectors.py writes from the frozen Python oracle. Nothing is
// hand-written here. The integration sections live in tests/g16_oracle_parity/.

use super::py_casefold::py_casefold;
use super::py_ignorecase_eq::py_ignorecase_eq;
use super::py_lower::py_lower;
use super::py_lower_char::py_lower_char;
use serde_json::Value;
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::OnceLock;

/// Shares the parsed g16 oracle document within a test process.
fn g16_doc() -> &'static Value {
    /// Retains the document after its first successful parse.
    static DOC: OnceLock<Value> = OnceLock::new();
    DOC.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
        serde_json::from_str(&text).expect("g16-oracle-parity.json is valid JSON")
    })
}

/// The cases of one g16 section, in file order. Fails if the section is missing or empty.
fn section(name: &str) -> Vec<Value> {
    let cases = g16_doc()["sections"][name]
        .as_array()
        .unwrap_or_else(|| panic!("section `{name}` is missing from g16-oracle-parity.json"))
        .clone();
    assert!(!cases.is_empty(), "section `{name}` has no cases");
    cases
}

/// The message of a caught panic payload.
fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_string())
}

/// The characters of a slice as one String.
fn text(chars: &[char]) -> String {
    chars.iter().collect()
}

/// The `input` string of a case, as code points.
fn input_chars(case: &Value) -> Vec<char> {
    case["input"].as_str().expect("input is a string").chars().collect()
}

/// A code point from its JSON integer.
fn cp_of(value: &Value) -> u32 {
    value.as_u64().expect("cp is an integer") as u32
}

/// casefold_table: `py_lower` (existing) against each `lower`, and `py_casefold` against
/// each `casefold`, both per code point (`mappings`) and for the whole input.
///
/// Every mapping is also exercised in the whole-input fold to detect lost scalars.
#[test]
fn g16_casefold_table() {
    let cases = section("casefold_table");
    let mut failures: Vec<String> = Vec::new();

    for case in &cases {
        let name = case["name"].as_str().unwrap_or("<unnamed>");
        let want = &case["expected"];
        let got_lower = text(&py_lower(&input_chars(case)));
        let expected_lower = want["lower"].as_str().expect("lower is a string");
        if got_lower != expected_lower {
            failures.push(format!("  {name}: lower: want {expected_lower:?} got {got_lower:?}"));
        }
        for mapping in want["mappings"].as_array().expect("mappings is an array") {
            let cp = cp_of(&mapping["cp"]);
            let c = char::from_u32(cp).expect("cp is a scalar value");
            let got = text(&py_lower_char(c));
            let expected = mapping["lower"].as_str().expect("lower is a string");
            if got != expected {
                failures.push(format!("  {name} U+{cp:04X}: lower: want {expected:?} got {got:?}"));
            }
        }
    }

    let casefold = catch_unwind(AssertUnwindSafe(|| {
        let mut found: Vec<String> = Vec::new();
        for case in &cases {
            let name = case["name"].as_str().unwrap_or("<unnamed>");
            let want = &case["expected"];
            let got = text(&py_casefold(&input_chars(case)));
            let expected = want["casefold"].as_str().expect("casefold is a string");
            if got != expected {
                found.push(format!("  {name}: casefold: want {expected:?} got {got:?}"));
            }
            for mapping in want["mappings"].as_array().expect("mappings is an array") {
                let cp = cp_of(&mapping["cp"]);
                let c = char::from_u32(cp).expect("cp is a scalar value");
                let got = text(&py_casefold(&[c]));
                let expected = mapping["casefold"].as_str().expect("casefold is a string");
                if got != expected {
                    found.push(format!("  {name} U+{cp:04X}: casefold: want {expected:?} got {got:?}"));
                }
            }
        }
        found
    }));
    match casefold {
        Ok(mut more) => failures.append(&mut more),
        Err(payload) => failures.push(format!("  casefold: {}", panic_text(payload))),
    }

    assert!(
        failures.is_empty(),
        "casefold_table: {} problems\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// ignorecase_pairs: for every unordered pair of distinct input code points, `py_ignorecase_eq`
/// must agree with the vector's `pairs`. The first case covers 3,037 candidate code points.
/// A pair whose `str.lower()` forms are equal is excluded from the vector by its derivation,
/// so those pairs are skipped.
#[test]
fn g16_ignore_case_pairs() {
    // slow: exhaustively compares about 4.6 million pairs over 3,037 code points
    // against the oracle's regex equivalence classes, including all negative pairs.
    let cases = section("ignorecase_pairs");
    let mut failures: Vec<String> = Vec::new();

    for case in &cases {
        let name = case["name"].as_str().unwrap_or("<unnamed>");
        let input = input_chars(case);
        let want: HashSet<(u32, u32)> = case["expected"]["pairs"]
            .as_array()
            .expect("pairs is an array")
            .iter()
            .map(|p| (cp_of(&p["left_cp"]), cp_of(&p["right_cp"])))
            .collect();
        let lowers: Vec<Vec<char>> = input.iter().map(|&c| py_lower_char(c)).collect();

        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let mut found: Vec<String> = Vec::new();
            for i in 0..input.len() {
                for j in (i + 1)..input.len() {
                    if lowers[i] == lowers[j] {
                        continue;
                    }
                    let (a, b) = (input[i], input[j]);
                    let key = (a.min(b) as u32, a.max(b) as u32);
                    let expected = want.contains(&key);
                    let got = py_ignorecase_eq(a, b);
                    if got != expected {
                        found.push(format!(
                            "  {name} U+{:04X} U+{:04X}: want {expected} got {got}",
                            key.0, key.1
                        ));
                    }
                }
            }
            found
        }));
        match outcome {
            Ok(mut more) => failures.append(&mut more),
            Err(payload) => {
                failures.push(format!("  {name}: {}", panic_text(payload)));
                break;
            }
        }
    }

    assert!(
        failures.is_empty(),
        "ignorecase_pairs: {} problems\n{}",
        failures.len(),
        failures.join("\n")
    );
}
