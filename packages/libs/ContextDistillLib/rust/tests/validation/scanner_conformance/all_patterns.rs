//! Every scanner against the oracle's exact match spans on all four v22 beds.

use super::scanner_matches::assert_scanner_matches;
use super::support::{bed_rows, scanner_vectors, ScannerBedRow};

/// Measures: every scanner's matches (start, end, groups) for all 26 patterns against the Python
/// oracle on all four beds (debug7, sample30, locomo, blind200), 509 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/scanner-vectors-v22.json;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared scanners).
#[test]
fn test_scanner_conformance_all_patterns() {
    // Checks every scanner across all four complete source beds against the
    // oracle's exact match spans; reducing the bed would drop conformance coverage.
    let vecs = scanner_vectors();
    let rows = vecs["rows"].as_array().unwrap();
    let pattern_names = vecs["pattern_names"].as_array().unwrap();

    // Load all JSONL originals in the same order as scanner vectors.
    let beds = ["debug7", "sample30", "locomo", "blind200"];
    let mut originals: Vec<(String, String, String)> = Vec::new(); // (bed, drawer_id, original)
    for bed in &beds {
        for row in bed_rows::<ScannerBedRow>(bed) {
            let drawer_id = row.drawer_id.unwrap_or_else(|| "?".to_string());
            originals.push((bed.to_string(), drawer_id, row.original));
        }
    }
    assert_eq!(rows.len(), originals.len(), "row count mismatch");

    for (idx, (vec_row, (bed, drawer_id, original))) in
        rows.iter().zip(originals.iter()).enumerate()
    {
        let matches_obj = &vec_row["matches"];
        for name_val in pattern_names.iter() {
            let name = name_val.as_str().unwrap();
            let oracle_matches = matches_obj[name].as_array().unwrap();
            assert_scanner_matches(name, original, oracle_matches, idx, bed, drawer_id);
        }
    }
}
