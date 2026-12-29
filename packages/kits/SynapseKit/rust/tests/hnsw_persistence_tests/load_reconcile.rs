// codechi:test zit
//! Load reconciles add_payloads rows, before and after a reopen, and single rows
//! written before the first query.

use super::*;

/// A batch written while the graph is evicted is reconciled on the next load.
#[test]
fn load_reconciles_add_payloads_rows() {
    let (_scratch, db_path) = scratch_db("vk_membership_batch");
    let store = open_store(&db_path);
    persist_membership_fixture(&store);
    let build_count = store.hnsw_build_count_for(MODEL_ID);
    let batch = membership_batch();
    store.evict_float_indices();
    store.add_payloads(&batch).expect("write batch");
    assert!(!store.hnsw_index_resident(MODEL_ID), "batch must not eagerly load the graph");

    assert_membership_self_matches(&store, &batch);
    assert_eq!(store.hnsw_build_count_for(MODEL_ID), build_count, "load is not a rebuild");
}

/// Batch rows committed after the topology persist survive a process restart.
#[test]
fn load_reconciles_add_payloads_rows_after_reopen() {
    let (_scratch, db_path) = scratch_db("vk_membership_batch_reopen");
    let batch = membership_batch();
    {
        let store = open_store(&db_path);
        persist_membership_fixture(&store);
        store.add_payloads(&batch).expect("write batch before close");
    }

    let reopened = open_store(&db_path);
    assert!(!reopened.hnsw_index_resident(MODEL_ID));
    assert_membership_self_matches(&reopened, &batch);
    assert_eq!(reopened.hnsw_build_count_for(MODEL_ID), 0, "reopen must load, not rebuild");
}

/// Single writes with no resident graph must join the first graph served.
#[test]
fn load_reconciles_single_rows_written_before_first_query() {
    let (_scratch, db_path) = scratch_db("vk_membership_single_reopen");
    {
        let store = open_store(&db_path);
        persist_membership_fixture(&store);
    }

    let reopened = open_store(&db_path);
    let batch = membership_batch();
    assert!(!reopened.hnsw_index_resident(MODEL_ID));
    for input in &batch {
        reopened
            .add_payload(
                &input.item_id,
                input.vector_index,
                &input.payload,
                &input.model_id,
                &input.model_version,
                input.filed_at_ms,
            )
            .expect("single write before first query");
    }
    assert!(!reopened.hnsw_index_resident(MODEL_ID), "single writes must not create a graph");

    assert_membership_self_matches(&reopened, &batch);
    assert_eq!(reopened.hnsw_build_count_for(MODEL_ID), 0, "first query must load, not rebuild");
}
