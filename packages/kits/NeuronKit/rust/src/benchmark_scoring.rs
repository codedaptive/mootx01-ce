//! The deterministic scoring core of the migration recall-fidelity
//! benchmark (NEURONKIT_SPEC B-7). Gated against the shared BS-1..5 fixtures.
//!
//! Pure: a function of the expected concept ids and the per-query recalled
//! id lists. No branch handle, no estate, no recall I/O, no clock. The
//! `benchmark_live` performs the only substrate touch to produce
//! `found_per_query`, then delegates every metric here.
//! The live recall path is Bucket B (estate-blocked), tracked separately.

mod benchmark_score;
mod score;

pub use benchmark_score::BenchmarkScore;
pub use score::score;

#[cfg(test)]
mod tests {
    //! Conformance fixtures (BS-1..5).
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }
    fn fq(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter().map(|r| s(r)).collect()
    }

    // BS-1 — perfect migration: every concept recalled at rank 1.
    #[test]
    fn perfect_recall() {
        let r = score(&s(&["a", "b", "c"]), &fq(&[&["a"], &["b"], &["c"]]));
        assert_eq!(r.query_count, 3);
        assert!((r.recall_overlap - 1.0).abs() < 1e-6);
        assert!((r.recall_precision - 1.0).abs() < 1e-6);
        assert!((r.mean_reciprocal_rank - 1.0).abs() < 1e-6);
        assert!(r.not_found_in_branch.is_empty());
        assert!(r.new_in_branch.is_empty());
    }

    // BS-2 — silent loss: one concept never recalled (C-13 signal).
    #[test]
    fn silent_loss() {
        let r = score(&s(&["a", "b"]), &fq(&[&["a"], &[]]));
        assert!((r.recall_overlap - 0.5).abs() < 1e-6); // 1∩ / 2∪
        assert!((r.recall_precision - 1.0).abs() < 1e-6); // 1∩ / 1 found
        assert!((r.mean_reciprocal_rank - 0.5).abs() < 1e-6); // (1.0 + 0.0)/2
        assert_eq!(r.not_found_in_branch, s(&["b"]));
        assert!(r.new_in_branch.is_empty());
    }

    // BS-3 — rank sensitivity + surplus.
    #[test]
    fn rank_and_surplus() {
        let r = score(&s(&["a", "b"]), &fq(&[&["x", "a"], &["b", "y"]]));
        assert!((r.recall_overlap - 0.5).abs() < 1e-6); // 2∩ / 4∪
        assert!((r.recall_precision - 0.5).abs() < 1e-6); // 2∩ / 4 found
        assert!((r.mean_reciprocal_rank - 0.75).abs() < 1e-6); // a@2(0.5)+b@1(1.0) /2
        assert!(r.not_found_in_branch.is_empty());
        assert_eq!(r.new_in_branch, s(&["x", "y"])); // surplus, sorted
    }

    // BS-4 — empty is the guarded 0, never a trap.
    #[test]
    fn empty_is_zero_not_trap() {
        let r = score(&[], &[]);
        assert_eq!(r.query_count, 0);
        assert_eq!(r.recall_overlap, 0.0);
        assert_eq!(r.recall_precision, 0.0);
        assert_eq!(r.mean_reciprocal_rank, 0.0);
        assert!(r.not_found_in_branch.is_empty());
        assert!(r.new_in_branch.is_empty());
    }

    // BS-5 — union semantics: recalled by ANY query counts (C-13), but MRR
    // pairing is per-query.
    #[test]
    fn found_union_across_queries() {
        let r = score(&s(&["a", "b"]), &fq(&[&["a", "b"], &[]]));
        assert!(r.not_found_in_branch.is_empty());
        assert!((r.recall_overlap - 1.0).abs() < 1e-6);
        assert!((r.mean_reciprocal_rank - 0.5).abs() < 1e-6); // a@1 in q0; b not in q1
    }
}
