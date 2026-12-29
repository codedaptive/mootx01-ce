//! Digests, token estimates and the enrichment split on all four v22 beds.

use super::support::{
    bed_rows, scanner_vectors, DigestBedRow, SplitEnrichmentBedRow, SplitEnrichmentVectors,
};

use context_distill_lib::digest::{estimate_tokens, source_digest, split_enrichment};
use serde::Deserialize;

/// Measures: source_digest and estimate_tokens on every row's original against the oracle's source_sha256 and metrics.original_tokens_est, all four v22 beds (debug7, sample30, locomo, blind200), 509 rows; split_enrichment is called on each row's combined text and must not panic.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/{debug7,sample30,locomo,blind200}-intent-span-v22.jsonl; docs/reference/CONTEXTDISTILLLIB_SPEC.md:202 (C-1: digests and counts; :160 lets v22 fixtures test shared primitives).
#[test]
fn test_digest_fields_via_bed_jsonl() {
    // Load each JSONL bed and cross-check source_digest and estimate_tokens
    // against the stored oracle values in the JSONL rows.
    let beds = ["debug7", "sample30", "locomo", "blind200"];

    for bed in &beds {
        for (i, row) in bed_rows::<DigestBedRow>(bed).into_iter().enumerate() {
            let original = row.original.as_str();
            let drawer_id = row.drawer_id.as_deref().unwrap_or("?");

            // source_digest check
            let expected_sha = row.source_sha256.as_str();
            let got_sha = source_digest(original);
            assert_eq!(
                got_sha, expected_sha,
                "source_digest mismatch bed={} row={} drawer_id={}",
                bed, i, drawer_id
            );

            // estimate_tokens check
            let expected_tok = row.metrics.original_tokens_est;
            let got_tok = estimate_tokens(original);
            assert_eq!(
                got_tok, expected_tok,
                "estimate_tokens mismatch bed={} row={} drawer_id={}",
                bed, i, drawer_id
            );

            // split_enrichment check
            let enrichment_trailer = row.enrichment_trailer.as_deref().unwrap_or("");
            let combined = if enrichment_trailer.is_empty() {
                original.to_string()
            } else {
                format!("{} {}", original, enrichment_trailer)
            };
            // test_split_enrichment_oracle checks the expected split;
            // this call only verifies that splitting does not panic.
            let (_body, _trailer) = split_enrichment(&combined);
        }
    }
}

/// Measures: split_enrichment's (body, trailer) on each row's original plus enrichment trailer against the oracle's split_enrichment, all four v22 beds, 509 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/scanner-vectors-v22.json and Vectors/{debug7,sample30,locomo,blind200}-intent-span-v22.jsonl; docs/reference/CONTEXTDISTILLLIB_SPEC.md:202 (C-1; :160 lets v22 fixtures test shared primitives).
#[test]
fn test_split_enrichment_oracle() {
    // Verify split_enrichment against the oracle values in scanner-vectors-v22.json.
    let vecs = SplitEnrichmentVectors::deserialize(scanner_vectors()).expect("invalid split enrichment vectors");
    let rows = vecs.rows;
    let beds = ["debug7", "sample30", "locomo", "blind200"];

    // Load all JSONL rows in order (same order as scanner vectors)
    let mut jsonl_rows: Vec<(String, SplitEnrichmentBedRow)> = Vec::new();
    for bed in &beds {
        for row in bed_rows::<SplitEnrichmentBedRow>(bed) {
            jsonl_rows.push((bed.to_string(), row));
        }
    }

    assert_eq!(rows.len(), jsonl_rows.len(), "row count mismatch between vector file and JSONL");

    for (idx, (vec_row, (bed, jsonl_row))) in rows.iter().zip(jsonl_rows.iter()).enumerate() {
        let original = jsonl_row.original.as_str();
        let enrichment_trailer = jsonl_row.enrichment_trailer.as_deref().unwrap_or("");
        let combined = if enrichment_trailer.is_empty() {
            original.to_string()
        } else {
            format!("{} {}", original, enrichment_trailer)
        };

        let (body, trailer) = split_enrichment(&combined);

        let exp_body = vec_row.split_enrichment.body.as_str();
        let exp_trailer = vec_row.split_enrichment.trailer.as_str();
        let drawer_id = vec_row.drawer_id.as_deref().unwrap_or("?");

        assert_eq!(
            body, exp_body,
            "split_enrichment body mismatch bed={} row={} drawer_id={}",
            bed, idx, drawer_id
        );
        assert_eq!(
            trailer, exp_trailer,
            "split_enrichment trailer mismatch bed={} row={} drawer_id={}",
            bed, idx, drawer_id
        );
    }
}
