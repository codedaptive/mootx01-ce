use super::pre_read_faults::open_one_with_faulting_storage;
use super::support::*;
use super::*;
use persistence_kit::StorageError;

#[test]
fn intake_failures_name_the_swift_verb() {
    let cases = [
        ("enqueueMissingDrawers", "drawers"),
        ("sweepReindexMissing", "corpus_index_state"),
        ("rollupAfterReindex", "nodes"),
        ("collectReindexJobs", "corpus_index_state"),
        ("backfillSSCFacts", "drawers"),
        ("capture", "corpus_index_state"),
    ];
    let mut failures = Vec::new();
    for (label, table) in cases {
        let result = std::panic::catch_unwind(|| {
            let (mut coord, handle, cell) = open_one_with_faulting_storage(table);
            if label != "backfillSSCFacts" && label != "rollupAfterReindex" {
                let corpus = crate::test_support::attached_corpus(
                    &coord, &handle, coord.inventory_snapshot_storage(&handle).unwrap(),
                    vec![EmbeddingModelConfig::Deterministic],
                );
                coord.register_corpus(&handle, corpus).unwrap();
            }
            let plan = if label == "enqueueMissingDrawers" {
                let drawer = coord.capture(&handle, cap_frame("missing content"), NOW).unwrap();
                let ids = std::collections::HashSet::from([drawer.id]);
                Some(coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap())
            } else {
                None
            };
            cell.arm(StorageError::TransactionConflict { detail: "intake fault".into() });
            let error = match label {
                "enqueueMissingDrawers" => coord.finish_missing_drawers(plan.unwrap()).map(|_| ()),
                "sweepReindexMissing" => coord.sweep_reindex_missing(&handle, None, NOW).map(|_| ()),
                "rollupAfterReindex" => coord.rollup_after_reindex(&handle, NOW),
                "collectReindexJobs" => coord.collect_reindex_jobs(&handle, NOW).map(|_| ()),
                "backfillSSCFacts" => coord.backfill_ssc_facts(&handle, NOW).map(|_| ()),
                "capture" => coord.capture_with_mode(
                    &handle, cap_frame("capture control"), NOW, crate::intake::WriteMode::Impatient,
                ).map(|_| ()),
                _ => unreachable!(),
            }.expect_err("the armed storage read must fail");
            match error {
                VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. }) => {
                    assert_eq!(verb, label, "{label}");
                }
                other => panic!("{label}: expected estate failure, got {other:?}"),
            }
        });
        if result.is_err() {
            eprintln!("{label}: FAIL");
            failures.push(label);
        } else {
            eprintln!("{label}: PASS");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
