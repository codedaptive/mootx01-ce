// codechi:test zit
// transaction_ownership_tests.rs: the public wrappers' own transactions, and empty inputs.

use crate::error::CorpusKitResult;
use crate::index_state_operational::{
    INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED,
};
use crate::index_state_store::CorpusIndexStateStore;
use crate::provider_configuration_store::CorpusProviderConfigurationStore;
use crate::provider_coverage_store::CorpusProviderCoverageStore;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use super::fixtures::{coverage_row, id_set, ids, in_caller_block, ix_state, local_estate};
use super::tap::{read_fault, surfaced};
use super::test_constants::{INDEX, LATER_MILLIS, LSA, SENTINEL};

/// The public wrappers keep their own transaction behaviour. The retained clear opens one
/// transaction for a non-empty input, does no work for an empty one, and surfaces a block
/// failure once. Every other public read and write of the three stores opens none. The public
/// generation sweep is not atomic: its counter reset survives a later read fault.
#[test]
fn public_defaults_keep_transaction_ownership() {
    let (storage, tap) = local_estate(&[
        ix_state("r", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state("a", INDEX_BIT_LEXICALLY_INDEXED),
    ]);
    let config = CorpusProviderConfigurationStore::new(Arc::clone(&storage));
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&storage));
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    index.clear_shared_rows_retained(&[]).expect("empty retained clear");
    assert_eq!(tap.events(), Vec::<String>::new(), "an empty retained clear does no work");

    let opened = tap.transactions();
    index.clear_shared_rows_retained(&ids(&["r"])).expect("retained clear");
    assert_eq!(
        tap.transactions() - opened,
        1,
        "a non-empty retained clear opens one transaction"
    );
    assert_eq!(
        index.state("r").map(|state| state.map(|s| s.operational_bitmap)),
        Ok(Some(INDEX_BIT_REMOVED)),
        "and commits its write"
    );
    tap.fail_read(Some(INDEX));
    assert_eq!(
        index.clear_shared_rows_retained(&ids(&["r"])),
        Err(surfaced(read_fault(INDEX))),
        "its block failure surfaces once, not wrapped twice"
    );
    tap.fail_read(None);

    let opened = tap.transactions();
    let candidates = id_set(&["a", "r"]);
    index.active_indexed_count().expect("active count");
    index.active_indexed_states().expect("active states");
    index.active_indexed_content_ids(&candidates).expect("active ids");
    index.removed_content_ids(&candidates).expect("removed ids");
    index.states_for(&ids(&["a", "r"])).expect("batch");
    index.state("a").expect("one state");
    index.all_states().expect("all states");
    index.count_excluding(SENTINEL).expect("count excluding");
    index.shared_rows_retained_content_ids().expect("retained");
    index.basis_generation().expect("generation");
    index.soft_remove("a", LATER_MILLIS, false).expect("soft remove");
    index.update_bitmap("r", INDEX_BIT_REMOVED).expect("bitmap update");
    index.advance(&ix_state("b", INDEX_BIT_LEXICALLY_INDEXED)).expect("advance");
    config.mark_current("gen-1", LATER_MILLIS).expect("mark current");
    config.generation_token().expect("token");
    config.invalidate().expect("invalidate");
    coverage.mark_covered(&[coverage_row("b", LSA, "d1")], LATER_MILLIS).expect("mark covered");
    coverage.covered_content_ids(LSA, "d1").expect("covered ids");
    coverage.covered_count(LSA, "d1").expect("covered count");
    coverage.coverage_for("b").expect("coverage for");
    coverage.clear("b").expect("coverage clear");
    coverage.clear_all().expect("coverage clear all");
    index.clear("b").expect("clear one");
    index.clear_all_except_retained_tombstones().expect("clear except retained");
    index.clear_all().expect("clear all");
    assert_eq!(
        tap.transactions() - opened,
        0,
        "every other public read and write opens none"
    );

    let opened = tap.transactions();
    index.increment_basis_generation().expect("increment");
    index.reset_generation_sweep().expect("sweep");
    assert_eq!(tap.transactions() - opened, 0, "the public generation verbs open none");

    index.increment_basis_generation().expect("increment before the fault");
    tap.fail_read(Some(INDEX));
    let sweep = index.reset_generation_sweep();
    tap.fail_read(None);
    assert_eq!(sweep, Err(surfaced(read_fault(INDEX))), "the sweep surfaces the read fault");
    assert_eq!(
        index.basis_generation(),
        Ok(0),
        "the public sweep is not atomic: its counter reset survives the later fault"
    );
}

/// Empty inputs do no work: inside the caller's block no statement is counted and no row is
/// read or written, and the public empty batch counts no statement.
#[test]
fn empty_inputs_do_no_work() {
    let (storage, tap) =
        local_estate(&[ix_state("r", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED)]);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        tap.clear_events();
        let before = index.state_read_statements();
        assert!(index.states_for_from(&[], rows)?.is_empty(), "an empty batch returns nothing");
        assert_eq!(index.state_read_statements(), before, "and counts no statement");
        assert!(index.removed_content_ids_from(&HashSet::new(), rows)?.is_empty(), "no removed");
        assert!(
            index.active_indexed_content_ids_from(&HashSet::new(), rows)?.is_empty(),
            "no active"
        );
        index.clear_shared_rows_retained_into(&[], rows)?;
        assert_eq!(tap.events(), Vec::<String>::new(), "no row is read or written");
        Ok(())
    })
    .expect("empty block");

    let before = index.state_read_statements();
    assert_eq!(index.states_for(&[]), Ok(HashMap::new()), "the public empty batch");
    assert_eq!(index.state_read_statements(), before, "costs no statement");
    assert_eq!(index.shared_rows_retained_content_ids(), Ok(ids(&["r"])), "nothing was cleared");
}
