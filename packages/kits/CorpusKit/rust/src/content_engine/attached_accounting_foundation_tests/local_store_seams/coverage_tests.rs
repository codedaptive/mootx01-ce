// codechi:test zit
// coverage_tests.rs: coverage store seams.

use crate::error::CorpusKitResult;
use crate::provider_coverage_store::CorpusProviderCoverageStore;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use super::super::test_constants::NOW_MILLIS;
use super::fixtures::{coverage_row, id_set, in_caller_block, local_estate, string_map};
use super::test_constants::{LSA, RI};

/// Coverage reads, the single-content clear and the full clear run through the caller's
/// handle, and the reads agree with the public wrappers before any write.
#[test]
fn coverage_reads_clear_one_all_uses_caller_rows() {
    let (storage, tap) = local_estate(&[]);
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&storage));
    coverage
        .mark_covered(
            &[
                coverage_row("c1", LSA, "d1"),
                coverage_row("c1", RI, "d1"),
                coverage_row("c2", LSA, "d1"),
                coverage_row("c3", LSA, "stale"),
            ],
            NOW_MILLIS,
        )
        .expect("seed coverage");
    let public_covered = coverage.covered_content_ids(LSA, "d1").expect("public covered");

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        let covered = coverage.covered_content_ids_from(LSA, "d1", rows)?;
        assert_eq!(covered, public_covered, "the caller read matches the public read");
        assert_eq!(covered, id_set(&["c1", "c2"]), "covered under the exact digest");
        assert_eq!(coverage.covered_count_from(LSA, "d1", rows)?, 2, "count under the digest");
        assert_eq!(
            coverage.coverage_for_from("c1", rows)?,
            string_map(&[(LSA, "d1"), (RI, "d1")]),
            "every model row of c1"
        );
        coverage.clear_into("c1", rows)?;
        assert_eq!(coverage.coverage_for_from("c1", rows)?, HashMap::new(), "c1 cleared");
        assert_eq!(
            coverage.coverage_for_from("c2", rows)?,
            string_map(&[(LSA, "d1")]),
            "c2 kept"
        );
        assert_eq!(
            coverage.coverage_for_from("c3", rows)?,
            string_map(&[(LSA, "stale")]),
            "c3 kept"
        );
        assert_eq!(coverage.covered_count_from(LSA, "d1", rows)?, 1, "the block sees its clear");
        coverage.clear_all_into(rows)?;
        assert_eq!(
            coverage.covered_content_ids_from(LSA, "d1", rows)?,
            HashSet::new(),
            "the full clear drops every row"
        );
        Ok(())
    })
    .expect("coverage block");
    assert_eq!(coverage.covered_count(LSA, "d1"), Ok(0), "the full clear is committed");
    assert_eq!(coverage.coverage_for("c3"), Ok(HashMap::new()), "no row survives");
}
