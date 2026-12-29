// codechi:test rit
// failure_rollback_tests.rs: faults stop later writes, and a caller rollback restores local state.

use crate::error::CorpusKitResult;
use crate::index_state_operational::{
    INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED,
};
use crate::index_state_store::CorpusIndexStateStore;
use crate::provider_configuration_store::CorpusProviderConfigurationStore;
use crate::provider_coverage_store::CorpusProviderCoverageStore;
use persistence_kit::{IsolationLevel, StorageError};
use std::collections::HashMap;
use std::sync::Arc;
use super::super::test_constants::NOW_MILLIS;
use super::fixtures::{
    bitmap_from, coverage_row, ids, in_caller_block, ix_state, local_estate, string_map,
};
use super::tap::{delete_fault, read_fault, surfaced};
use super::test_constants::{GENERATION, INDEX, LATER_MILLIS, LSA};

/// A read fault stops every write after it, both in the retained clear and in the sweep,
/// whose single counter write comes before the failed scan, and the surfaced error is the
/// fault as one `StoreUnavailable`. A delete fault stops the single delete.
#[test]
fn failure_stops_subsequent_writes() {
    let (storage, tap) =
        local_estate(&[ix_state("f1", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED)]);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    in_caller_block(&storage, &tap, |rows| {
        tap.clear_events();
        tap.fail_read(Some(INDEX));
        assert_eq!(
            index.clear_shared_rows_retained_into(&ids(&["f1"]), rows),
            Err(surfaced(read_fault(INDEX))),
            "the read fault surfaces once as StoreUnavailable"
        );
        assert_eq!(tap.with_prefix("update"), 0, "the retained clear writes nothing after it");

        tap.clear_events();
        assert_eq!(
            index.reset_generation_sweep_into(rows),
            Err(surfaced(read_fault(INDEX))),
            "the sweep surfaces the read fault"
        );
        assert_eq!(
            tap.count(&format!("upsert {GENERATION}")),
            1,
            "the counter reset ran once, before the state scan"
        );
        assert_eq!(tap.with_prefix("update"), 0, "no row update after the failed scan");

        tap.fail_read(None);
        tap.fail_delete(Some(INDEX));
        tap.clear_events();
        assert_eq!(
            index.clear_all_except_retained_tombstones_into(rows),
            Err(surfaced(delete_fault(INDEX))),
            "the delete fault surfaces"
        );
        assert_eq!(tap.with_prefix("delete"), 1, "one delete, no retry");
        tap.fail_delete(None);
    });
}

/// A caller transaction that fails after every helper ran rolls back all local state: the
/// token, the coverage rows, the index states and the generation counter return to their
/// committed values.
#[test]
fn caller_rollback_restores_all_local_state() {
    let (storage, tap) = local_estate(&[
        ix_state("a", INDEX_BIT_LEXICALLY_INDEXED),
        ix_state("r", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
    ]);
    let config = CorpusProviderConfigurationStore::new(Arc::clone(&storage));
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&storage));
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));
    config.mark_current("gen-0", NOW_MILLIS).expect("seed token");
    coverage.mark_covered(&[coverage_row("c1", LSA, "d1")], NOW_MILLIS).expect("seed coverage");
    for _ in 0..3 {
        index.increment_basis_generation().expect("seed generation");
    }
    let committed_states = index.all_states().expect("committed states");

    let mut inside = None;
    tap.refuse_outer(true);
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        let run = || -> CorpusKitResult<_> {
            config.mark_current_into("gen-1", LATER_MILLIS, &rows)?;
            coverage.clear_into("c1", &rows)?;
            coverage.mark_covered_into(&[coverage_row("c9", LSA, "d9")], LATER_MILLIS, &rows)?;
            index.soft_remove_into("a", LATER_MILLIS, false, &rows)?;
            index.clear_shared_rows_retained_into(&ids(&["r"]), &rows)?;
            index.advance_into(&ix_state("fresh", 0), &rows)?;
            index.update_bitmap_into("fresh", INDEX_BIT_LEXICALLY_INDEXED, &rows)?;
            index.increment_basis_generation_into(&rows)?;
            index.reset_generation_sweep_into(&rows)?;
            Ok((
                config.generation_token_from(&rows)?,
                coverage.coverage_for_from("c9", &rows)?,
                index.basis_generation_from(&rows)?,
                bitmap_from(&index, "fresh", &rows)?,
            ))
        };
        inside = Some(run());
        Err(StorageError::BackendUnavailable { reason: "forced rollback".to_string() })
    });
    tap.refuse_outer(false);
    assert!(outcome.is_err(), "the forced failure surfaces");
    let (token, c9, generation, fresh) =
        inside.expect("the block ran").expect("every helper ran on the caller's rows");
    assert_eq!(token, Some("gen-1".to_string()), "the block reads its own token");
    assert_eq!(c9, string_map(&[(LSA, "d9")]), "the block reads its own coverage");
    assert_eq!(generation, 0, "the block reads its own sweep");
    assert_eq!(fresh, Some(INDEX_BIT_LEXICALLY_INDEXED), "the block reads its own bitmap update");

    assert_eq!(config.generation_token(), Ok(Some("gen-0".to_string())), "token restored");
    assert_eq!(coverage.coverage_for("c1"), Ok(string_map(&[(LSA, "d1")])), "c1 restored");
    assert_eq!(coverage.coverage_for("c9"), Ok(HashMap::new()), "c9 rolled back");
    assert_eq!(index.all_states(), Ok(committed_states), "every index state restored");
    assert_eq!(index.basis_generation(), Ok(3), "the committed counter is restored");
}
