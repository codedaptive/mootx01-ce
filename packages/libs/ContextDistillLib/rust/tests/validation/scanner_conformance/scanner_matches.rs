//! The per-row assertion that one Rust scanner matches the oracle's spans and groups.

use context_distill_lib::scanners::scan_by_name;
use serde_json::Value;

// ---------------------------------------------------------------------------
// Helper: convert oracle JSON match record to (start, end, groups)
// ---------------------------------------------------------------------------

fn oracle_match(m: &Value) -> (usize, usize, Vec<Option<String>>) {
    let s = m["s"].as_u64().unwrap() as usize;
    let e = m["e"].as_u64().unwrap() as usize;
    let g_arr = m["g"].as_array().unwrap();
    let groups: Vec<Option<String>> = g_arr
        .iter()
        .map(|v| if v.is_null() { None } else { Some(v.as_str().unwrap().to_string()) })
        .collect();
    (s, e, groups)
}

// ---------------------------------------------------------------------------
// Core assertion: Rust scanner matches oracle for one pattern on one row
// ---------------------------------------------------------------------------

pub(super) fn assert_scanner_matches(
    pattern_name: &str,
    original: &str,
    oracle_matches: &[Value],
    row_idx: usize,
    bed: &str,
    drawer_id: &str,
) {
    let rust_matches = scan_by_name(pattern_name, original)
        .unwrap_or_else(|| panic!("Unknown pattern: {}", pattern_name));

    let expected_count = oracle_matches.len();
    let actual_count = rust_matches.len();
    assert_eq!(
        actual_count, expected_count,
        "Pattern {} row #{} bed={} drawer_id={}: \
         expected {} matches, got {}\n\
         First oracle match: {:?}\n\
         First Rust match: {:?}",
        pattern_name, row_idx, bed, drawer_id, expected_count, actual_count,
        oracle_matches.first(),
        rust_matches.first(),
    );

    for (i, (oracle, rust)) in oracle_matches.iter().zip(rust_matches.iter()).enumerate() {
        let (exp_s, exp_e, exp_g) = oracle_match(oracle);
        assert_eq!(
            rust.start_cp, exp_s,
            "Pattern {} row #{} bed={} drawer_id={} match #{}: \
             start_cp expected {}, got {}",
            pattern_name, row_idx, bed, drawer_id, i, exp_s, rust.start_cp
        );
        assert_eq!(
            rust.end_cp, exp_e,
            "Pattern {} row #{} bed={} drawer_id={} match #{}: \
             end_cp expected {}, got {}",
            pattern_name, row_idx, bed, drawer_id, i, exp_e, rust.end_cp
        );
        assert_eq!(
            rust.groups.len(), exp_g.len(),
            "Pattern {} row #{} bed={} drawer_id={} match #{}: \
             groups.len() expected {}, got {}",
            pattern_name, row_idx, bed, drawer_id, i, exp_g.len(), rust.groups.len()
        );
        for (gi, (exp, act)) in exp_g.iter().zip(rust.groups.iter()).enumerate() {
            assert_eq!(
                act, exp,
                "Pattern {} row #{} bed={} drawer_id={} match #{} group[{}]: \
                 expected {:?}, got {:?}",
                pattern_name, row_idx, bed, drawer_id, i, gi, exp, act
            );
        }
    }
}
