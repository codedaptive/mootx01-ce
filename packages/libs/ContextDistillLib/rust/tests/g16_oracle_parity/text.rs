// codechi:test zit
//! The text sections: scanner_unicode_digits, split_enrichment, estimate_tokens,
//! normalized_terms, shape and py_whitespace_tokens.

use super::support::{cases, compare, load_sections, run_section};
use super::text_checks::{
    check_estimate_tokens, check_normalized_terms, check_shape, check_split_enrichment,
    check_whitespace_tokens,
};

use context_distill_lib::scanners::scan_by_name;
use serde_json::{json, Value};

#[test]
fn g16_scanner_unicode_digits() {
    let sections = load_sections();
    let rows = cases(sections, "scanner_unicode_digits");
    run_section("scanner_unicode_digits", &rows, |case| {
        let pattern = case["input"]["pattern"].as_str().expect("scanner pattern");
        let text = case["input"]["text"].as_str().expect("scanner text");
        let matches = scan_by_name(pattern, text)
            .ok_or_else(|| format!("unknown scanner {pattern}"))?;
        let actual: Vec<Value> = matches.iter().map(|matched| {
            // G-10: separate Rust's full match at index 0 from the numbered captures.
            json!({
                "start": matched.start_cp, "end": matched.end_cp,
                "text": matched.groups[0], "groups": &matched.groups[1..],
            })
        }).collect();
        compare(json!(actual), &case["expected"])
    });
}

/// split_enrichment: `digest::split_enrichment`.
#[test]
fn g16_split_enrichment() {
    let sections = load_sections();
    run_section(
        "split_enrichment",
        &cases(sections, "split_enrichment"),
        check_split_enrichment,
    );
}

/// estimate_tokens: `digest::estimate_tokens`.
#[test]
fn g16_estimate_tokens() {
    let sections = load_sections();
    run_section(
        "estimate_tokens",
        &cases(sections, "estimate_tokens"),
        check_estimate_tokens,
    );
}

/// normalized_terms: `terms::normalized_terms`.
#[test]
fn g16_normalized_terms() {
    let sections = load_sections();
    run_section(
        "normalized_terms",
        &cases(sections, "normalized_terms"),
        check_normalized_terms,
    );
}

/// shape: `shape::classify_record`.
#[test]
fn g16_shape() {
    let sections = load_sections();
    run_section("shape", &cases(sections, "shape"), check_shape);
}

/// py_whitespace_tokens: `python_text::py_split` and `python_text::py_strip`.
#[test]
fn g16_py_whitespace_tokens() {
    let sections = load_sections();
    run_section(
        "py_whitespace_tokens",
        &cases(sections, "py_whitespace_tokens"),
        check_whitespace_tokens,
    );
}
